# 题目：修改时间与文件锁状态

实现：

```rust
pub fn touch_modified(
    path: &std::path::Path,
    modified: std::time::SystemTime,
) -> std::io::Result<()>;
pub fn exclusive_flag(file: &std::fs::File) -> std::io::Result<bool>;
pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)>;
```

要求：

1. `touch_modified`：只把文件的修改时间设置为 `modified`，长度不变。
2. `exclusive_flag`：尝试排他锁；拿到后立即解锁并返回 `Ok(true)`；被挡住返回 `Ok(false)`；其它错误返回 `Err`。
3. `busy_len`：尝试排他锁；拿到后立即解锁并返回 `Ok((false, 文件当前字节长度))`；被挡住返回 `Ok((true, 0))`；其它错误返回 `Err`。
4. 都不使用 `unsafe`，只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
