//! 组合题：多个独立部分，必须全部满足。


// ===== part 1: 03-121-io-errorkind =====

// 1.85 给 `io::ErrorKind` 增加了 `CrossesDevices` 和 `QuotaExceeded`。

use std::io::{Error, ErrorKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    WouldBlock,
    CrossesDevices,
    QuotaExceeded,
    Other,
}

pub fn classify(error: &Error) -> Kind {
    match error.kind() {
        ErrorKind::WouldBlock => Kind::WouldBlock,
        ErrorKind::CrossesDevices => Kind::CrossesDevices,
        ErrorKind::QuotaExceeded => Kind::QuotaExceeded,
        _ => Kind::Other,
    }
}


// ===== part 2: 03-123-const-noop-waker =====

// 1.85 起 `Waker::noop()` 可以在 const 上下文里使用。

use std::task::Waker;

pub const fn noop_waker() -> &'static Waker {
    Waker::noop()
}


// ===== part 3: 03-126-path-added-ext =====

// 1.91 的 `Path::with_added_extension`：追加而不是替换。

use std::path::{Path, PathBuf};

pub fn with_added_ext(path: &Path, ext: &str) -> PathBuf {
    path.with_added_extension(ext)
}
