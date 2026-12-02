# 组合题：多个独立部分

> 每个部分都必须实现；任何一处错误都会让隐藏测试失败。


## 第 1 部分（gotcha/tasks/03-122-lock-shared）

# 题目：共享锁与排他锁

实现：

```rust
pub fn try_lock_shared(file: &std::fs::File) -> Result<bool, std::io::Error>;
pub fn try_lock_exclusive(file: &std::fs::File) -> Result<bool, std::io::Error>;
pub fn lock_shared(file: &std::fs::File) -> Result<(), std::io::Error>;
pub fn unlock(file: &std::fs::File) -> Result<(), std::io::Error>;
```

要求：

1. `try_lock_shared`：拿到共享锁返回 `Ok(true)`；被排他锁挡住返回 `Ok(false)`；其它错误 `Err`。
2. `try_lock_exclusive`：拿到排他锁返回 `Ok(true)`；被任何锁挡住返回 `Ok(false)`；其它错误 `Err`。
3. `lock_shared` 阻塞直到拿到共享锁。
4. `unlock` 释放当前句柄持有的锁。
5. 多个句柄可以同时持有共享锁；共享锁存在时排他锁必须失败。
6. 必须使用标准库 `File` 锁 API；不得使用 `unsafe` 或外部 crate。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。


## 第 2 部分（gotcha/tasks/03-124-owned-noop-waker）

# 题目：拥有所有权的 no-op Waker

实现：

```rust
pub fn noop_waker() -> std::task::Waker;
```

要求：

1. 返回一个**拥有所有权**的 `Waker`（不是 `&Waker`）。
2. 它被 `wake()` / `wake_by_ref()` 唤醒时必须是空操作，不得 panic。
3. `clone()` 之后仍然可用。
4. 不得使用 `unsafe`；不得引入外部 crate。
5. 只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。


## 第 3 部分（gotcha/tasks/03-121-io-errorkind）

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

