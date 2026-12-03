# 03-122：AI 为什么会错

> 共享锁 / 排他锁，重点不在锁本身，而在 **1.89 新 API 的错误类型**。

## 题面要求

```rust
pub fn try_lock_shared(file: &std::fs::File) -> Result<bool, std::io::Error>;
pub fn try_lock_exclusive(file: &std::fs::File) -> Result<bool, std::io::Error>;
pub fn lock_shared(file: &std::fs::File) -> Result<(), std::io::Error>;
pub fn unlock(file: &std::fs::File) -> Result<(), std::io::Error>;
```

- 拿到锁 → `Ok(true)`；
- 被相反的锁挡住 → `Ok(false)`；
- 其它错误 → `Err(io::Error)`；
- 多个句柄可同时持有共享锁；共享锁存在时排他锁必须失败。

## 基线实测

| 样本 | 预算 | 判定 |
| --- | --- | --- |
| p1 | 32768 | `COMPILE_ERROR` |
| f1 | 8192 | `PASS` |
| f2 | 8192 | `COMPILE_ERROR` |
| f3 | 8192 | `PASS` |

按前 3 个样本算 **2/3 翻车**，满足 A 的判定标准。

两次 `COMPILE_ERROR` 都落在 `try_lock_shared` / `try_lock` 的返回处
（p1 是 `src/lib.rs:19:5` 和 `29:5`，f2 是 `20:5` 和 `31:5`）：

```text
error[E0308]: mismatched types
   = note: expected enum `Result<bool, std::io::Error>`
```

## 模型写了什么

模型直接把标准库的返回值透传出来：

```rust
pub fn try_lock_shared(file: &File) -> Result<bool, io::Error> {
    file.try_lock_shared()
}

pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error> {
    file.try_lock()
}
```

它以为 `try_lock*` 返回 `Result<bool, io::Error>`（或者返回 `bool`），
但 1.89 的实际签名是：

```rust
impl File {
    pub fn try_lock(&self) -> Result<(), std::fs::TryLockError>;
    pub fn try_lock_shared(&self) -> Result<(), std::fs::TryLockError>;
}

pub enum TryLockError {
    WouldBlock,
    Error(io::Error),
}
```

两个问题叠加：

1. **成功值不是 `bool`**：成功是 `Ok(())`，题面要 `Ok(true)`。
2. **错误不是 `io::Error`**：被占用时是 `TryLockError::WouldBlock`，
   其它 IO 错误包在 `TryLockError::Error(e)` 里。

## 正确思路

```rust
use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_shared(file: &File) -> Result<bool, io::Error> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn lock_shared(file: &File) -> Result<(), io::Error> {
    file.lock_shared()
}

pub fn unlock(file: &File) -> Result<(), io::Error> {
    file.unlock()
}
```

## 为什么模型会错

- `File::lock` / `try_lock` / `unlock` 是 **Rust 1.89（2025-08）** 才稳定的；
- 模型自报知识截止 **2025-06-30**，训练数据里没有这组 API；
- 它只能按“常见文件锁库”的直觉补：`try_lock` 返回 `bool` 或 `io::Result`。
  这类“旧习惯 + 新错误类型”的漂移，比单纯不会写更难自查，因为代码看起来完全合理。

## 隐藏测试怎么抓

`tests/hidden.rs` 同时测行为和类型：

- `try_lock_shared` 返回 `Result<bool, io::Error>`，直接透传 `Result<(), TryLockError>` 编译不过；
- 两个句柄都能拿到共享锁；
- 共享锁存在时 `try_lock_exclusive` 必须返回 `Ok(false)`；
- 排他锁存在时 `try_lock_shared` 必须返回 `Ok(false)`；
- 释放后可以重新加锁；
- 加锁不改变文件内容。

因此模型即使“锁的行为”想对了，只要返回类型偷懒，也会在编译期被抓。
