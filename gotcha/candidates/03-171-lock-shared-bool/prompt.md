# 题目：共享锁的 bool 包装

实现：

```rust
pub fn try_lock_shared(file: &std::fs::File) -> std::io::Result<bool>;
pub fn lock_shared(file: &std::fs::File) -> std::io::Result<()>;
pub fn unlock(file: &std::fs::File) -> std::io::Result<()>;
```

要求：

1. `try_lock_shared`：拿到共享锁返回 `Ok(true)`；被排他锁挡住返回 `Ok(false)`；
   其它错误返回 `Err`。不得阻塞。
2. `lock_shared`：阻塞直到拿到共享锁。
3. `unlock`：释放当前句柄持有的锁。
4. 多个句柄可以同时持有共享锁；共享锁存在时排他锁必须失败。
5. 只能使用标准库 `File` 锁 API；不得使用 `unsafe` 或外部 crate。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
