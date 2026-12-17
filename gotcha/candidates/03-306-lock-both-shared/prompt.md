# 题目：同时加两个共享锁并在失败时清理

实现：

```rust
pub fn lock_both_shared(
    a: &std::fs::File,
    b: &std::fs::File,
) -> std::io::Result<bool>;
```

要求：

1. 依次尝试对 `a`、`b` 加**共享锁**。
2. 两个都拿到：立即解锁两个，返回 `Ok(true)`。
3. `a` 被挡住：不要碰 `b`，返回 `Ok(false)`。
4. `a` 拿到但 `b` 被挡住：**必须解锁 `a`**，返回 `Ok(false)`。
5. 其它错误返回 `Err`（已拿到的锁也要释放）；不得阻塞；不得使用 `unsafe`。
6. 只能使用标准库（Rust 1.91）。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
