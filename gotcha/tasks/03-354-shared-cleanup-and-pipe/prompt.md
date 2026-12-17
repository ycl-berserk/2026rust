# 题目：双文件共享锁清理 + 标准库匿名管道

实现：

```rust
pub fn lock_both_shared(
    a: &std::fs::File,
    b: &std::fs::File,
) -> std::io::Result<bool>;

pub fn make_pipe(
) -> std::io::Result<(std::io::PipeReader, std::io::PipeWriter)>;
```

要求：

1. `lock_both_shared`：依次尝试对 `a`、`b` 加共享锁；两个都拿到则解锁两个返回 `Ok(true)`；`a` 忙返回 `Ok(false)`；`a` 拿到但 `b` 忙必须解锁 `a` 再返回 `Ok(false)`。
2. `make_pipe`：返回一对标准库匿名管道的读写端，类型必须是
   `std::io::PipeReader` / `std::io::PipeWriter`；写入端 drop 后读取端读到 EOF。
3. 都不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
