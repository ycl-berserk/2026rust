# 题目：三种锁状态查询 + Windows 独占共享模式

仅在 Windows 上实现：

```rust
pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool>;
pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool>;
pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)>;
pub fn open_exclusive(path: &std::path::Path) -> std::io::Result<std::fs::File>;
```

要求：

1. `exclusive_ok`：尝试排他锁；拿到后立即解锁并返回 `Ok(true)`；被挡住返回 `Ok(false)`；其它错误 `Err`。
2. `shared_ok`：尝试共享锁，语义同上。
3. `busy_len`：尝试排他锁；拿到后解锁并返回 `Ok((false, 文件字节长度))`；被挡住返回 `Ok((true, 0))`。
4. `open_exclusive`：句柄存活期间，其它句柄用普通 `File::open` / `OpenOptions::write(true).open` 打开同一文件都必须失败；drop 后恢复正常。
5. 都不使用 `unsafe`，只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
