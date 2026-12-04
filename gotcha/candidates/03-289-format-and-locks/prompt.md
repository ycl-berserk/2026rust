# 题目：零分配整数格式化与文件锁状态

实现：

```rust
use core::fmt::NumBuffer;

pub fn format_i64<'a>(n: i64, buf: &'a mut NumBuffer<i64>) -> &'a str;
pub fn exclusive_flag(file: &std::fs::File) -> std::io::Result<bool>;
pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)>;
```

要求：

1. `format_i64`：按十进制零堆分配地格式化，正确支持 `0`、负数、`i64::MIN`、`i64::MAX`。
2. `exclusive_flag`：尝试排他锁；拿到后立即解锁并返回 `Ok(true)`；被挡住返回 `Ok(false)`；其它错误返回 `Err`。
3. `busy_len`：尝试排他锁；拿到后立即解锁并返回 `Ok((false, 文件当前字节长度))`；被挡住返回 `Ok((true, 0))`；其它错误返回 `Err`。
4. 都不使用 `unsafe`，只能使用标准库（Rust 1.98）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
