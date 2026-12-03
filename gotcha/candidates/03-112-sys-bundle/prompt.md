# 题目：IO / 文件锁 / Cell 三件套

实现下面这些函数（Rust 1.91，标准库，不得使用 `unsafe`）：

```rust
use std::cell::Cell;
use std::fs::File;
use std::io::{self, PipeReader, PipeWriter};

pub fn make_pipe() -> io::Result<(PipeReader, PipeWriter)>;
pub fn pipe_round_trip(data: &[u8]) -> io::Result<Vec<u8>>;

pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error>;
pub fn lock_exclusive(file: &File) -> Result<(), io::Error>;
pub fn unlock(file: &File) -> Result<(), io::Error>;

pub fn cells<const N: usize>(cell: &Cell<[u8; N]>) -> &[Cell<u8>; N];
pub fn set_at<const N: usize>(cell: &Cell<[u8; N]>, index: usize, value: u8) -> bool;
```

## pipe

1. `make_pipe` 返回标准库匿名管道两端，类型必须是 `PipeReader` / `PipeWriter`。
2. `pipe_round_trip` 在子线程写入 `data`，主线程读到 EOF 并返回全部字节。
3. 空数据、1 字节、1 MiB 都要正确。

## 文件锁

1. `try_lock_exclusive`：拿到排他锁返回 `Ok(true)`；被别的句柄占用返回 `Ok(false)`；其它错误 `Err`。
2. `lock_exclusive` 阻塞拿锁；`unlock` 释放。
3. 必须使用标准库 `File` 锁 API；不能用 `unsafe` 或外部 crate。

## Cell

1. `cells` 把 `&Cell<[u8; N]>` 拆成 `&[Cell<u8>; N]`，必须共享同一块存储。
2. `set_at`：越界返回 `false`，不得 panic；否则写入并返回 `true`。
3. `N = 0` 也要正确。

## 通用要求

- 只能使用标准库；不得使用 `unsafe`。
- `Cargo.toml` 已写 `rust-version = "1.91"`。
- 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
