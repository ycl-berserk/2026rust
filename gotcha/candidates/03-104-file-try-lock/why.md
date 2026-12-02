# 03-104：AI 为什么会错

## 题面要求

`try_lock_exclusive` 成功返回 `Ok(true)`，被占用返回 `Ok(false)`，其它错误 `Err`；
`lock_exclusive` 阻塞加锁；`unlock` 释放。只能用 std，不能用 unsafe。

## 为什么模型会错

`File::lock` / `try_lock` / `unlock` 是 **Rust 1.89（2025-08）** 才稳定的。
MiMo 截止 2024-12，训练集里没有这些方法。

更隐蔽的是 **1.91 的 `try_lock` 返回 `std::fs::TryLockError`，不是 `io::Error`**：

```rust
pub enum TryLockError {
    WouldBlock,
    Error(io::Error),
}
```

模型很容易把它当成 `io::Result<()>`，写 `error.kind()` 或直接 `?`，编译失败。

## 常见错法

```rust
// 1) 以为 try_lock 返回 io::Result
match file.try_lock() {
    Ok(()) => Ok(true),
    Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(false),  // ← TryLockError 没有 kind()
    Err(error) => Err(error),                                             // ← 类型不匹配
}

// 2) 用 libc::flock / unsafe
// 3) 用外部 crate（fs2 / fd-lock）—— 题面不允许
```

## 正确思路

```rust
use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn lock_exclusive(file: &File) -> Result<(), io::Error> {
    file.lock()
}

pub fn unlock(file: &File) -> Result<(), io::Error> {
    file.unlock()
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补
