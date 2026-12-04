# 题目：忙闲状态的 Option

实现：

```rust
pub fn is_busy_option(file: &std::fs::File) -> std::io::Result<Option<bool>>;
```

要求：

1. 尝试获取**排他锁**：被挡住返回“忙”的结果；拿到锁后立即解锁，返回“空闲”的结果。
2. 其它错误返回 `Err`；不得阻塞；不得使用 `unsafe`。
3. 只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
