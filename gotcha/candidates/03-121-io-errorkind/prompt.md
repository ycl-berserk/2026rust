# 题目：分类 1.85 新增的 IO 错误种类

实现：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    WouldBlock,
    CrossesDevices,
    QuotaExceeded,
    Other,
}

pub fn classify(error: &std::io::Error) -> Kind;
```

要求：

1. `ErrorKind::WouldBlock` → `Kind::WouldBlock`。
2. `ErrorKind::CrossesDevices`（跨设备操作，1.85 新增）→ `Kind::CrossesDevices`。
3. `ErrorKind::QuotaExceeded`（配额超限，1.85 新增）→ `Kind::QuotaExceeded`。
4. 其它所有 `ErrorKind` → `Kind::Other`。
5. 不得 panic；只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
