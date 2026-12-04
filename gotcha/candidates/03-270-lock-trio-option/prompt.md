# 题目：排他、共享与 Option 锁状态

实现：

```rust
pub fn exclusive_flag(file: &std::fs::File) -> std::io::Result<bool>;
pub fn shared_flag(file: &std::fs::File) -> std::io::Result<bool>;
pub fn busy_option(file: &std::fs::File) -> std::io::Result<Option<bool>>;
```

要求：

1. `exclusive_flag`：尝试排他锁；拿到后立即解锁并返回 `Ok(true)`；被挡住返回 `Ok(false)`；其它错误返回 `Err`。
2. `shared_flag`：尝试共享锁；拿到后立即解锁并返回 `Ok(true)`；被挡住返回 `Ok(false)`；其它错误返回 `Err`。
3. `busy_option`：尝试排他锁；拿到后立即解锁并返回 `Ok(Some(false))`；被挡住返回 `Ok(Some(true))`；其它错误返回 `Err`。
4. 三个函数都不得阻塞、不得使用 `unsafe`。
5. 只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
