# 题目：按路径共享锁

实现：

```rust
pub fn try_shared_path(path: &std::path::Path) -> std::io::Result<bool>;
```

要求：

1. 以只读方式打开文件。
2. 尝试获取**共享锁**：拿到 `Ok(true)`；被排他锁挡住 `Ok(false)`；其它错误 `Err`。
3. 拿到锁后立即解锁；不得阻塞。
4. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
