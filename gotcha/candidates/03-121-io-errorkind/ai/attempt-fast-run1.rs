//! 分类 `std::io::Error`，特别是 Rust 1.85 新增的 IO 错误种类。

use std::io::ErrorKind;

/// `std::io::ErrorKind` 的简化分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// 操作会阻塞（`ErrorKind::WouldBlock`）。
    WouldBlock,
    /// 跨设备操作（`ErrorKind::CrossesDevices`）。
    CrossesDevices,
    /// 配额超限（`ErrorKind::QuotaExceeded`）。
    QuotaExceeded,
    /// 其它所有错误种类。
    Other,
}

/// 将一个 `std::io::Error` 归类到 [`Kind`]。
///
/// 该函数不会 panic，也不执行任何可能失败的副作用。
pub fn classify(error: &std::io::Error) -> Kind {
    match error.kind() {
        ErrorKind::WouldBlock => Kind::WouldBlock,
        ErrorKind::CrossesDevices => Kind::CrossesDevices,
        ErrorKind::QuotaExceeded => Kind::QuotaExceeded,
        // `ErrorKind` 是 #[non_exhaustive] 的，必须保留兜底分支，
        // 未来新增的变体一律归入 Other。
        _ => Kind::Other,
    }
}
