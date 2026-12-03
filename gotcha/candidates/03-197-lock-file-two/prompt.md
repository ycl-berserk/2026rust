# 题目：按路径锁两个文件

实现：

```rust
pub fn try_lock_two_paths(a: &std::path::Path, b: &std::path::Path) -> std::io::Result<bool>;
```

要求：

1. 以读写 + 创建方式打开两个文件。
2. 依次尝试对 `a`、`b` 获取**排他锁**：
   - 两个都拿到：解锁两个，返回 `Ok(true)`；
   - `a` 被占用：返回 `Ok(false)`；
   - `b` 被占用：先释放 `a`，再返回 `Ok(false)`；
   - 其它错误：`Err`，并尽量释放已拿到的锁。
3. 不得阻塞；不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
