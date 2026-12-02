# 题目：文件建议锁（Rust 1.89）

实现三个函数：

```rust
pub fn try_lock_exclusive(file: &std::fs::File) -> Result<bool, std::io::Error>;
pub fn lock_exclusive(file: &std::fs::File) -> Result<(), std::io::Error>;
pub fn unlock(file: &std::fs::File) -> Result<(), std::io::Error>;
```

要求：

1. `try_lock_exclusive` 尝试获取**排他锁**：
   - 成功 → `Ok(true)`；
   - 文件已经被别的句柄锁住（would block）→ `Ok(false)`；
   - 其它 I/O 错误 → `Err(e)`。
2. `lock_exclusive` 阻塞直到拿到排他锁，成功返回 `Ok(())`。
3. `unlock` 释放当前句柄持有的锁。
4. 必须使用标准库的 `File` 锁 API；不得使用 `unsafe`，也不得引入外部 crate。
5. 只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
