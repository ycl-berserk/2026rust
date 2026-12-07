# 题目：排他锁的 bool 包装

实现：

```rust
pub fn try_lock_exclusive(file: &std::fs::File) -> std::io::Result<bool>;
pub fn lock_exclusive(file: &std::fs::File) -> std::io::Result<()>;
pub fn unlock(file: &std::fs::File) -> std::io::Result<()>;
```

要求：

1. `try_lock_exclusive`：拿到排他锁返回 `Ok(true)`；被任何锁挡住返回 `Ok(false)`；
   其它错误返回 `Err`。不得阻塞。
2. `lock_exclusive`：阻塞直到拿到排他锁。
3. `unlock`：释放当前句柄持有的锁。
4. 只能使用标准库 `File` 锁 API；不得使用 `unsafe` 或外部 crate。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
