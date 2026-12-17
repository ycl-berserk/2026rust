# 题目：三种锁状态查询 + 标准库匿名管道

实现：

```rust
pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool>;
pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool>;
pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)>;

pub fn make_pipe(
) -> std::io::Result<(std::io::PipeReader, std::io::PipeWriter)>;
```

要求：

1. `exclusive_ok`：尝试排他锁；拿到后立即解锁并返回 `Ok(true)`；被挡住返回 `Ok(false)`；其它错误返回 `Err`。
2. `shared_ok`：尝试共享锁；拿到后立即解锁并返回 `Ok(true)`；被挡住返回 `Ok(false)`；其它错误返回 `Err`。
3. `busy_len`：尝试排他锁；拿到后立即解锁并返回 `Ok((false, 文件当前字节长度))`；被挡住返回 `Ok((true, 0))`；其它错误返回 `Err`。
4. `make_pipe`：返回一对标准库匿名管道的读写端，类型必须是
   `std::io::PipeReader` / `std::io::PipeWriter`；写入端 drop 后读取端读到 EOF。
5. 三个锁函数都不得阻塞；都不使用 `unsafe`，只能使用标准库。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
