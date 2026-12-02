# 组合题：多个独立部分

> 每个部分都必须实现；任何一处错误都会让隐藏测试失败。


## 第 1 部分（03-121-io-errorkind）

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


## 第 2 部分（03-123-const-noop-waker）

﻿# 题目：const 的 no-op Waker

实现：

```rust
pub const fn noop_waker() -> &'static std::task::Waker;
```

要求：

1. 必须是 **`const fn`**，能在 `const` 上下文里调用，例如：
   ```rust
   const W: &'static std::task::Waker = noop_waker();
   ```
2. 返回的 `Waker` 被 `wake()` / `wake_by_ref()` 唤醒时必须是空操作，不得 panic。
3. `Waker::clone` 之后仍然可用；`wake` / `wake_by_ref` 不得 panic。
4. 不得使用 `unsafe`；不得引入外部 crate。
5. 只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。



## 第 3 部分（03-126-path-added-ext）

# 题目：追加扩展名（不是替换）

实现：

```rust
pub fn with_added_ext(path: &std::path::Path, ext: &str) -> std::path::PathBuf;
```

要求：

1. 在文件名末尾**追加**一个扩展名，而不是替换已有扩展名：
   - `foo.tar` + `"gz"` → `foo.tar.gz`
   - `foo` + `"txt"` → `foo.txt`
   - `foo.tar.gz` + `"zip"` → `foo.tar.gz.zip`
2. 目录部分保持不变：`dir/foo` + `"rs"` → `dir/foo.rs`。
3. `ext` 为空字符串时返回原路径的拷贝。
4. 不得 panic；只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。

