use crate::error::{PtyError, PtyResult};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

/// Embedded interactive pseudo-terminal backed by `portable-pty` and `vt100::Parser`.
pub struct PtyTerminal {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
    parser: Arc<Mutex<vt100::Parser>>,
}

impl PtyTerminal {
    /// Spawn a local shell (`$SHELL` or `/bin/sh`) in `cwd` with initial `rows x cols`
    /// and return `(terminal, output_notify_rx)`.
    pub fn spawn(
        rows: u16,
        cols: u16,
        cwd: &Path,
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

        let shell_bin = std::env::var("SHELL").unwrap_or_else(|_| String::from("/bin/sh"));
        let mut cmd = CommandBuilder::new(shell_bin);
        cmd.cwd(cwd);
        cmd.env("TERM", "xterm-256color");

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

        let parser = Arc::new(Mutex::new(vt100::Parser::new(rows.max(4), cols.max(16), 0)));
        let parser_bg = Arc::clone(&parser);
        let (notify_tx, notify_rx) = mpsc::unbounded_channel();

        // Dedicated OS thread for blocking PTY read -> vt100 parser
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 {
                    break;
                }
                if let Ok(mut guard) = parser_bg.lock() {
                    guard.process(&buf[..n]);
                }
                let _ = notify_tx.send(());
            }
        });

        Ok((
            Self {
                master: pair.master,
                writer,
                child,
                parser,
            },
            notify_rx,
        ))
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
}

impl Drop for PtyTerminal {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}
