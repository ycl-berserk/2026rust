use thiserror::Error;

/// Errors returned by `tcanvas-pty` pseudo-terminal management.
#[derive(Debug, Error)]
pub enum PtyError {
    /// Failed to open or configure the pseudo-terminal.
    #[error("pty spawn error: {0}")]
    Spawn(String),

    /// Failed to write to or resize the PTY.
    #[error("pty I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Convenience result alias for `tcanvas-pty`.
pub type PtyResult<T> = Result<T, PtyError>;
