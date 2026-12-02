# 题目：排他锁同步文件

实现：

```rust
pub fn try_lock_and_sync(file: &std::fs::File) -> std::io::Result<bool>;
```

要求：

1. 尝试获取**排他锁**：
   - 拿到锁：调用 `sync_all`，解锁，返回 `Ok(true)`；
   - 锁被占用：返回 `Ok(false)`；
   - 其它错误：`Err`。
2. 不得阻塞；不得改变文件内容。
3. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
