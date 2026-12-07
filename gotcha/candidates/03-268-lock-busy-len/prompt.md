# 题目：忙闲状态与文件长度

实现：

```rust
pub fn busy_and_len(file: &std::fs::File) -> std::io::Result<(bool, u64)>;
```

要求：

1. 尝试获取**排他锁**。
2. 被挡住时返回 `(true, 0)`。
3. 拿到锁后立即解锁，返回 `(false, 文件当前字节长度)`。
4. 其它错误返回 `Err`；不得阻塞；不得使用 `unsafe`。
5. 只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
