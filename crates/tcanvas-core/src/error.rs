use thiserror::Error;

/// Errors returned by `tcanvas-core` domain, CRDT, and persistence operations.
#[derive(Debug, Error)]
pub enum CoreError {
    /// Filesystem I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// JSON serialization or deserialization error.
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// Invalid `.tcanvas` document format or version.
    #[error("invalid .tcanvas format: {0}")]
    InvalidFormat(String),

    /// Color parsing error.
    #[error("invalid color specification: {0}")]
    InvalidColor(String),

    /// Referenced widget was not found.
    #[error("widget not found: {0}")]
    WidgetNotFound(String),
}

/// Convenience result alias for `tcanvas-core`.
pub type CoreResult<T> = Result<T, CoreError>;
