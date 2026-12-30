use crate::error::{PtyError, PtyResult};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use tokio::sync::{broadcast, mpsc};

const MAX_RAW_HISTORY_BYTES: usize = 256 * 1024;

/// Bounded history for late joiners. Append without shifting the previous
/// 256 KiB of output on every keystroke once the history is full.
#[derive(Default)]
pub struct RawHistory(VecDeque<u8>);

impl RawHistory {
    pub fn append(&mut self, bytes: &[u8]) {
        let tail = &bytes[bytes.len().saturating_sub(MAX_RAW_HISTORY_BYTES)..];
        let excess = (self.0.len() + tail.len()).saturating_sub(MAX_RAW_HISTORY_BYTES);
        self.0.drain(..excess);
        self.0.extend(tail.iter().copied());
    }

    #[must_use]
    pub fn snapshot(&self) -> Vec<u8> {
        self.0.iter().copied().collect()
    }
}

struct ScreenMirror {
    parser: vt100::Parser,
    size: (u16, u16),
    cells: Vec<vt100::Cell>,
    lines: Vec<String>,
}

impl ScreenMirror {
    fn new(rows: u16, cols: u16) -> Self {
        Self {
            parser: vt100::Parser::new(rows, cols, 1000),
            size: (0, 0),
            cells: Vec::new(),
            lines: Vec::new(),
        }
    }

    // vt100 doesn't report dirty rows. Compare the cells directly so that
    // unchanged rows don't allocate a String per cell on every PTY wake-up.
    // Cursor motion alone needs no plain-text event.
    fn refresh(&mut self) -> bool {
        let screen = self.parser.screen();
        let (rows, cols) = screen.size();
        let resized = self.size != (rows, cols);
        if resized {
            self.size = (rows, cols);
            self.cells.resize(
                usize::from(rows) * usize::from(cols),
                vt100::Cell::default(),
            );
            self.lines.resize_with(usize::from(rows), String::new);
        }
        let mut changed = resized;
        for row in 0..rows {
            let mut dirty = resized;
            let start = usize::from(row) * usize::from(cols);
            for col in 0..cols {
                let previous = &mut self.cells[start + usize::from(col)];
                if let Some(cell) = screen.cell(row, col) {
                    if cell != previous {
                        previous.clone_from(cell);
                        dirty = true;
                    }
                }
            }
            if dirty {
                // vt100 knows that a wide glyph's second cell isn't a space.
                let mut next = screen.contents_between(row, 0, row, cols);
                next.truncate(next.trim_end().len());
                let line = &mut self.lines[usize::from(row)];
                if *line != next {
                    *line = next;
                    changed = true;
                }
            }
        }
        changed
    }
}

/// Embedded interactive pseudo-terminal backed by `portable-pty` and `vt100::Parser`.
///
/// Streams raw ANSI/VT100 bytes directly to `xterm.js` frontends (for 100% native local
/// terminal fidelity including `vim`, `htop`, TrueColor, and cursor motion) while keeping
/// a `vt100::Parser` mirror for TUI fallback and plain-text sync.
pub struct PtyTerminal {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
    screen: Arc<Mutex<ScreenMirror>>,
    raw_history: Arc<Mutex<RawHistory>>,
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

        let screen = Arc::new(Mutex::new(ScreenMirror::new(rows.max(4), cols.max(16))));
        let raw_history = Arc::new(Mutex::new(RawHistory::default()));
        let (raw_tx, _) = broadcast::channel::<Vec<u8>>(256);

        let parser_bg = Arc::clone(&screen);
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
                    guard.parser.process(chunk);
                }
                if let Ok(mut hist) = history_bg.lock() {
                    hist.append(chunk);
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
                screen,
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
        guard.snapshot()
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
        if let Ok(mut guard) = self.screen.lock() {
            guard.parser.set_size(r, c);
        }
        Ok(())
    }

    /// Extract the current visible terminal screen lines from `vt100::Screen`.
    #[must_use]
    pub fn screen_lines(&self) -> Vec<String> {
        let Ok(mut screen) = self.screen.lock() else {
            return Vec::new();
        };
        screen.refresh();
        screen.lines.clone()
    }

    /// For the single sync pump. Skip cloning a snapshot when no visible
    /// text changed since the last screen read.
    #[must_use]
    pub fn changed_screen_lines(&self) -> Option<Vec<String>> {
        let mut screen = self.screen.lock().ok()?;
        screen.refresh().then(|| screen.lines.clone())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_history_only_retains_the_latest_window() {
        let mut history = RawHistory::default();
        history.append(&vec![b'a'; MAX_RAW_HISTORY_BYTES - 1]);
        history.append(b"abc");
        history.append(b"d");
        let bytes = history.snapshot();
        assert_eq!(bytes.len(), MAX_RAW_HISTORY_BYTES);
        assert!(bytes.ends_with(b"abcd"));
        let oversized: Vec<_> = (0..MAX_RAW_HISTORY_BYTES + 100)
            .map(|i| (i % 251) as u8)
            .collect();
        history.append(&oversized);
        assert_eq!(history.snapshot(), oversized[100..]);
    }

    #[test]
    fn screen_refresh_reuses_unchanged_rows_and_skips_cursor_only_updates() {
        let mut mirror = ScreenMirror::new(4, 20);
        mirror.parser.process("unchanged\r\n汉字 abc".as_bytes());
        assert!(mirror.refresh());
        assert_eq!(mirror.lines[1], "汉字 abc");
        let first = mirror.lines[0].as_ptr();
        mirror.parser.process(b"\x1b[2;1H");
        assert!(!mirror.refresh());
        mirror.parser.process(b"\x1b[2Knext");
        assert!(mirror.refresh());
        assert_eq!(mirror.lines[0].as_ptr(), first);
        assert_eq!(mirror.lines[1], "next");
        mirror.parser.process(b"\x1b[2;1H\x1b[31mnext");
        assert!(!mirror.refresh());
    }

    #[test]
    fn screen_refresh_handles_fragmented_ansi_scrolling_and_resizing() {
        let mut mirror = ScreenMirror::new(4, 20);
        for chunk in [
            b"A\r\nB\r\nC\r\nD\r\nE".as_slice(),
            b"\x1b[2;",
            b"5Hmade",
            b"\x1b[3;1H\x1b[M",
            b"\x1b[?1049halt",
            b"\x1b[?1049l",
            b"\x1b[2J",
        ] {
            mirror.parser.process(chunk);
            mirror.refresh();
            let expected: Vec<_> = mirror
                .parser
                .screen()
                .rows(0, 20)
                .map(|s| s.trim_end().to_owned())
                .collect();
            assert_eq!(mirror.lines, expected);
        }
        mirror.parser.set_size(6, 15);
        assert!(mirror.refresh());
        assert_eq!(mirror.lines.len(), 6);
        assert!(!mirror.refresh());
    }
}
