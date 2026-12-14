use crate::error::{PtyError, PtyResult};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use tokio::sync::{broadcast, mpsc};

const MAX_RAW_HISTORY_BYTES: usize = 256 * 1024;

/// Embedded interactive pseudo-terminal backed by `portable-pty` and `vt100::Parser`.
///
/// Streams raw ANSI/VT100 bytes directly to `xterm.js` frontends (for 100% native local
/// terminal fidelity including `vim`, `htop`, TrueColor, and cursor motion) while keeping
/// a `vt100::Parser` mirror for TUI fallback and plain-text sync.
pub struct PtyTerminal {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
    parser: Arc<Mutex<vt100::Parser>>,
    raw_history: Arc<Mutex<VecDeque<u8>>>,
    raw_tx: broadcast::Sender<Vec<u8>>,
}

impl PtyTerminal {
    /// Spawn a local shell (`$SHELL` or `/bin/sh`) in `cwd` with initial `rows x cols`
    /// and return `(terminal, output_notify_rx)`.
    pub fn spawn(
        rows: u16,
        cols: u16,
        cwd: &Path,
    ) -> PtyResult<(Self, mpsc::UnboundedReceiver<()>)> {
        Self::spawn_with_shell(rows, cols, cwd, &detect_default_shell())
    }

    /// Start an explicitly selected shell, without modifying process-wide SHELL.
    pub fn spawn_with_shell(
        rows: u16,
        cols: u16,
        cwd: &Path,
        shell_bin: &str,
    ) -> PtyResult<(Self, mpsc::UnboundedReceiver<()>)> {
        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(PtySize {
                rows: rows.max(4),
                cols: cols.max(16),
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| PtyError::Spawn(e.to_string()))?;

        let mut cmd = CommandBuilder::new(shell_bin);
        cmd.cwd(cwd);
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        #[cfg(unix)]
        {
            // Avoid unreadable bright-green-background blocks on WSL NTFS (777) directories (`ow`/`tw`)
            cmd.env(
                "LS_COLORS",
                "di=01;34:ln=01;36:ex=01;32:ow=01;36:tw=01;36:st=01;34:*.rs=00;33:*.md=00;35:*.ts=00;36:*.tsx=00;36:*.json=00;33",
            );
        }

        let child = pair
            .slave
            .spawn_command(cmd)
            .map_err(|e| PtyError::Spawn(e.to_string()))?;

        let mut reader = pair
            .master
            .try_clone_reader()
            .map_err(|e| PtyError::Spawn(e.to_string()))?;
        let writer = pair
            .master
            .take_writer()
            .map_err(|e| PtyError::Spawn(e.to_string()))?;

        let parser = Arc::new(Mutex::new(vt100::Parser::new(
            rows.max(4),
            cols.max(16),
            1000,
        )));
        let raw_history = Arc::new(Mutex::new(VecDeque::with_capacity(32 * 1024)));
        let (raw_tx, _) = broadcast::channel::<Vec<u8>>(256);

        let parser_bg = Arc::clone(&parser);
        let history_bg = Arc::clone(&raw_history);
        let raw_tx_bg = raw_tx.clone();
        let (notify_tx, notify_rx) = mpsc::unbounded_channel();

        // Dedicated OS thread for blocking PTY read -> vt100 mirror + raw ANSI ring buffer + live stream
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let chunk = &buf[..n];
                if let Ok(mut guard) = parser_bg.lock() {
                    guard.process(chunk);
                }
                if let Ok(mut hist) = history_bg.lock() {
                    hist.extend(chunk.iter().copied());
                    while hist.len() > MAX_RAW_HISTORY_BYTES {
                        hist.pop_front();
                    }
                }
                let _ = raw_tx_bg.send(chunk.to_vec());
                let _ = notify_tx.send(());
            }
        });

        Ok((
            Self {
                master: pair.master,
                writer,
                child,
                parser,
                raw_history,
                raw_tx,
            },
            notify_rx,
        ))
    }

    /// Subscribe to live raw ANSI byte chunks emitted by this PTY (for `xterm.js`).
    #[must_use]
    pub fn subscribe_raw(&self) -> broadcast::Receiver<Vec<u8>> {
        self.raw_tx.subscribe()
    }

    /// Return buffered recent raw ANSI bytes for hydrating newly opened `xterm.js` views.
    #[must_use]
    pub fn raw_history_bytes(&self) -> Vec<u8> {
        let Ok(guard) = self.raw_history.lock() else {
            return Vec::new();
        };
        guard.iter().copied().collect()
    }

    /// Forward raw keystroke bytes into the PTY stdin.
    pub fn write_bytes(&mut self, bytes: &[u8]) -> PtyResult<()> {
        self.writer.write_all(bytes)?;
        self.writer.flush()?;
        Ok(())
    }

    /// Resize both the underlying PTY and the `vt100` screen buffer.
    pub fn resize(&mut self, rows: u16, cols: u16) -> PtyResult<()> {
        let r = rows.max(4);
        let c = cols.max(16);
        self.master
            .resize(PtySize {
                rows: r,
                cols: c,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| PtyError::Spawn(e.to_string()))?;
        if let Ok(mut guard) = self.parser.lock() {
            guard.set_size(r, c);
        }
        Ok(())
    }

    /// Extract the current visible terminal screen lines from `vt100::Screen`.
    #[must_use]
    pub fn screen_lines(&self) -> Vec<String> {
        let Ok(guard) = self.parser.lock() else {
            return Vec::new();
        };
        let screen = guard.screen();
        let (rows, cols) = screen.size();
        let mut lines = Vec::with_capacity(rows as usize);
        for r in 0..rows {
            let mut line = String::with_capacity(cols as usize);
            for c in 0..cols {
                if let Some(cell) = screen.cell(r, c) {
                    let contents = cell.contents();
                    if contents.is_empty() {
                        line.push(' ');
                    } else {
                        line.push_str(&contents);
                    }
                } else {
                    line.push(' ');
                }
            }
            lines.push(line.trim_end().to_string());
        }
        lines
    }

    /// Terminate the child shell process.
    pub fn kill(&mut self) -> PtyResult<()> {
        self.child.kill()?;
        Ok(())
    }

    /// A child can exit before other processes release their copies of the PTY.
    pub fn has_exited(&mut self) -> PtyResult<bool> {
        Ok(self.child.try_wait()?.is_some())
    }
}

impl Drop for PtyTerminal {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

/// Detect the appropriate interactive shell across Windows, macOS, Linux, and WSL.
fn detect_default_shell() -> String {
    #[cfg(windows)]
    {
        if let Ok(pwsh) = std::env::var("TCANVAS_SHELL") {
            if !pwsh.trim().is_empty() {
                return pwsh;
            }
        }
        // Prefer PowerShell / pwsh over cmd.exe on Windows
        if std::process::Command::new("pwsh.exe")
            .arg("-Version")
            .output()
            .is_ok()
        {
            return String::from("pwsh.exe");
        }
        if std::process::Command::new("powershell.exe")
            .arg("-NoProfile")
            .arg("-Command")
            .arg("exit 0")
            .output()
            .is_ok()
        {
            return String::from("powershell.exe");
        }
        std::env::var("COMSPEC").unwrap_or_else(|_| String::from("cmd.exe"))
    }
    #[cfg(not(windows))]
    {
        if let Ok(shell) = std::env::var("SHELL") {
            if !shell.trim().is_empty() {
                return shell;
            }
        }
        if Path::new("/bin/zsh").exists() {
            return String::from("/bin/zsh");
        }
        if Path::new("/bin/bash").exists() {
            return String::from("/bin/bash");
        }
        String::from("/bin/sh")
    }
}
