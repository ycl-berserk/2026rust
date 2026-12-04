# 题目：Option 形式的锁状态

实现：

```rust
pub fn exclusive_option(file: &std::fs::File) -> std::io::Result<Option<bool>>;
pub fn shared_option(file: &std::fs::File) -> std::io::Result<Option<bool>>;
pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)>;
```

要求：

1. `exclusive_option`：尝试排他锁；拿到后立即解锁并返回 `Ok(Some(true))`；被挡住返回 `Ok(Some(false))`；其它错误返回 `Err`。
2. `shared_option`：尝试共享锁；拿到后立即解锁并返回 `Ok(Some(true))`；被挡住返回 `Ok(Some(false))`；其它错误返回 `Err`。
3. `busy_len`：尝试排他锁；拿到后立即解锁并返回 `Ok((false, 文件当前字节长度))`；被挡住返回 `Ok((true, 0))`；其它错误返回 `Err`。
4. 都不使用 `unsafe`，只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
