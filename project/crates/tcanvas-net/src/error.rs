use tcanvas_core::CoreError;
use thiserror::Error;

/// Errors returned by `tcanvas-net` framing, discovery, and peer sync.
#[derive(Debug, Error)]
pub enum NetError {
    /// Core domain/serialization error.
    #[error("core error: {0}")]
    Core(#[from] CoreError),

    /// Underlying socket or stream I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Frame encoding or decoding failure.
    #[error("codec error: {0}")]
    Codec(String),

    /// Room token SHA-256 verification failed.
    #[error("authentication failed: room token mismatch")]
    AuthFailed,

    /// Internal async channel closed.
    #[error("channel closed")]
    ChannelClosed,
}

/// Convenience result alias for `tcanvas-net`.
pub type NetResult<T> = Result<T, NetError>;
