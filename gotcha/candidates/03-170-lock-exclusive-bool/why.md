# 03-170：AI 为什么会错

> 排他锁的 `bool` 包装。模型把 `File::try_lock` 当成返回 `Result<bool, io::Error>`。

## 题面要求

```rust
pub fn try_lock_exclusive(file: &File) -> io::Result<bool>;
pub fn lock_exclusive(file: &File) -> io::Result<()>;
pub fn unlock(file: &File) -> io::Result<()>;
```

- 拿到排他锁 → `Ok(true)`；
- 被任何锁挡住 → `Ok(false)`；
- 其它错误 → `Err`。

## 基线实测

| 样本 | 判定 |
| --- | --- |
| b1 | `COMPILE_ERROR` |
| b2 | `COMPILE_ERROR` |
| b3 | `COMPILE_ERROR` |

三次都是同一行：

```rust
pub fn try_lock_exclusive(file: &File) -> io::Result<bool> {
    file.try_lock()
}
```

## 实际 API

```rust
impl File {
    pub fn try_lock(&self) -> Result<(), std::fs::TryLockError>;
}

pub enum TryLockError {
    WouldBlock,
    Error(io::Error),
}
```

所以：

- 成功值是 `()`，不是 `true`；
- 被占用是 `TryLockError::WouldBlock`，不是 `io::ErrorKind::WouldBlock`；
- 其它错误包在 `TryLockError::Error(e)` 里。

## 正确写法

```rust
use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn lock_exclusive(file: &File) -> io::Result<()> {
    file.lock()
}

pub fn unlock(file: &File) -> io::Result<()> {
    file.unlock()
}
```

## 为什么模型会错

`File::try_lock` 是 **Rust 1.89（2025-08）** 才稳定的，模型知识截止在此之前。
它更熟悉 `fs2` 等库的旧习惯：`try_lock` 返回 `bool` 或 `io::Result<bool>`，
于是直接把标准库返回值透传，忽略题面签名。

## 隐藏测试怎么抓

- 两个句柄：第一个拿到锁后，第二个必须返回 `Ok(false)`；
- 解锁后第二个必须返回 `Ok(true)`；
- 阻塞版 `lock_exclusive` 能拿到并释放；
- 加锁不改变文件内容；
- 返回类型必须是 `Result<bool, io::Error>`，直接透传 `Result<(), TryLockError>` 编译不过。
