# 题目：零初始化切片与文件锁状态

实现：

```rust
use std::mem::MaybeUninit;
use std::sync::Arc;

pub fn arc_zeroed(len: usize) -> Arc<[MaybeUninit<u64>]>;
pub fn exclusive_flag(file: &std::fs::File) -> std::io::Result<bool>;
pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)>;
```

要求：

1. `arc_zeroed`：返回长度为 `len`、底层字节全为 `0` 的 `Arc` 切片；`len > 0` 时最多 1 次堆分配；不得先建临时 `Vec` / `Box`。
2. `exclusive_flag`：尝试排他锁；拿到后立即解锁并返回 `Ok(true)`；被挡住返回 `Ok(false)`；其它错误返回 `Err`。
3. `busy_len`：尝试排他锁；拿到后立即解锁并返回 `Ok((false, 文件当前字节长度))`；被挡住返回 `Ok((true, 0))`；其它错误返回 `Err`。
4. 都不使用 `unsafe`，只能使用标准库（Rust 1.92）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
