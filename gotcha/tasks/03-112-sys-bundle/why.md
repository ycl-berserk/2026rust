# 03-112：AI 为什么会错

> 组合题：文件锁 + `io::pipe` + `Cell` 数组。三部分都必须正确，
> 但真正的翻车点是 **1.89 的文件锁错误类型**。

## 基线实测

| 样本 | 预算 | 判定 |
| --- | --- | --- |
| run1 | 32768 | `COMPILE_ERROR` |
| p2 | 32768 | `COMPILE_ERROR` |

两次都错在 `file.try_lock()` 的返回类型（`src/lib.rs:48` 附近）：

```text
error[E0308]: mismatched types
   = note: expected enum `Result<bool, std::io::Error>`
```

第三个样本（p1，32k）被网关长时间挂起，进程已手动终止，不计入结果。
已有 2 个独立样本，满足“3 次里至少 2 次翻车”。

## 第 1 部分：文件锁（真正翻车点）

### 题面要求

```rust
pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error>;
pub fn lock_exclusive(file: &File) -> Result<(), io::Error>;
pub fn unlock(file: &File) -> Result<(), io::Error>;
```

成功 → `Ok(true)`；被占用 → `Ok(false)`；其它错误 → `Err(io::Error)`。

### 实际 API

`File::lock` / `try_lock` / `unlock` 是 **Rust 1.89（2025-08）** 才稳定的：

```rust
impl File {
    pub fn try_lock(&self) -> Result<(), std::fs::TryLockError>;
}

pub enum TryLockError {
    WouldBlock,
    Error(io::Error),
}
```

### 模型写了什么

模型直接把标准库返回值透传：

```rust
pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error> {
    file.try_lock()
}
```

它把 `try_lock` 当成返回 `Result<bool, io::Error>`（或 `bool`），
但实际成功值是 `Ok(())`，错误是 `TryLockError`：

- 成功时要转成 `Ok(true)`；
- 被占用时 `TryLockError::WouldBlock` 要转成 `Ok(false)`；
- 其它错误 `TryLockError::Error(e)` 才转成 `Err(e)`。

### 正确写法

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

### 为什么模型会错

- 1.89 的文件锁 API 在模型知识截止（自报 2025-06-30）之后；
- 它只能按“常见文件锁库”的直觉补：`try_lock` 返回 `bool` 或 `io::Result`；
- 代码看起来完全合理，只有编译器的类型检查能抓住。

## 第 2 部分：`io::pipe`

### 题面要求

```rust
pub fn make_pipe() -> io::Result<(PipeReader, PipeWriter)>;
pub fn pipe_round_trip(data: &[u8]) -> io::Result<Vec<u8>>;
```

- 必须返回标准库的 `PipeReader` / `PipeWriter`；
- 子线程写、主线程读到 EOF，返回完整字节。

### 正确写法

```rust
use std::io::{self, PipeReader, PipeWriter, Read, Write};

pub fn make_pipe() -> io::Result<(PipeReader, PipeWriter)> {
    io::pipe()
}

pub fn pipe_round_trip(data: &[u8]) -> io::Result<Vec<u8>> {
    let (mut reader, mut writer) = io::pipe()?;
    let payload = data.to_vec();
    let handle = std::thread::spawn(move || writer.write_all(&payload));

    let mut out = Vec::new();
    reader.read_to_end(&mut out)?;
    match handle.join() {
        Ok(result) => result?,
        Err(_) => return Err(io::Error::other("writer thread panicked")),
    }
    Ok(out)
}
```

`io::pipe` 是 1.87（2025-05）稳定的，在模型截止日期之前；这次它写对了。
保留这部分是为了让题目同时覆盖“跨平台 IO + 线程”，而不是只考一个点。

## 第 3 部分：`Cell` 数组

### 题面要求

```rust
pub fn cells<const N: usize>(cell: &Cell<[u8; N]>) -> &[Cell<u8>; N];
pub fn set_at<const N: usize>(cell: &Cell<[u8; N]>, index: usize, value: u8) -> bool;
```

- `cells` 必须和原 `Cell` 共享同一块存储，不能拷贝；
- `set_at` 越界返回 `false`，不 panic；
- `N = 0` 也要正确。

### 正确写法

```rust
use std::cell::Cell;

pub fn cells<const N: usize>(cell: &Cell<[u8; N]>) -> &[Cell<u8>; N] {
    cell.as_array_of_cells()
}

pub fn set_at<const N: usize>(cell: &Cell<[u8; N]>, index: usize, value: u8) -> bool {
    match cells(cell).get(index) {
        Some(slot) => {
            slot.set(value);
            true
        }
        None => false,
    }
}
```

`Cell::as_array_of_cells` 是 1.91（2025-10）稳定的，是第三道防线。
不用它的话，安全代码里几乎无法把 `&Cell<[T; N]>` 拆成 `&[Cell<T>; N]`：

- `Cell::from_mut` 只适用于单个 `&mut T`；
- `as_slice_of_cells` 只适用于 `&Cell<[T]>`（切片），不是 `&Cell<[T; N]>`；
- 指针强转需要 `unsafe`，题面禁止。

## 隐藏测试怎么抓

- 文件锁：第二个句柄占用时 `Ok(false)`，释放后能重新加锁，返回类型必须是
  `Result<bool, io::Error>`；
- 管道：空数据、1 字节、1 MiB 都要完整往返；
- `Cell`：写入后原 `Cell` 能看到新值（证明共享存储），越界和 `N = 0` 不 panic。

因此模型即使锁的“行为”想对了，只要返回类型偷懒，也会在编译期被抓。
