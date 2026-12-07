# 题目：三种锁状态查询 + 原子 try_update

实现：

```rust
pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool>;
pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool>;
pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)>;

pub fn try_update(
    atom: &std::sync::atomic::AtomicUsize,
    f: impl FnMut(usize) -> Option<usize>,
) -> Result<usize, usize>;
```

要求：

1. 三个锁函数的语义同 `File::try_lock*`：拿到后立即解锁，被挡住返回“忙”，其它错误 `Err`。
2. `try_update`：如果 `f(current)` 返回 `Some(next)`，原子地写入 `next` 并返回 `Ok(写入前的值)`；返回 `None` 时不修改并返回 `Err(current)`。
3. 都不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
