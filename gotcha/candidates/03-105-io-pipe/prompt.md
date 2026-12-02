# 题目：匿名管道（Rust 1.87）

实现：

```rust
pub fn make_pipe() -> std::io::Result<(std::io::PipeReader, std::io::PipeWriter)>;
pub fn pipe_round_trip(data: &[u8]) -> std::io::Result<Vec<u8>>;
```

要求：

1. `make_pipe` 返回标准库的匿名管道两端，类型必须是 `std::io::PipeReader` / `std::io::PipeWriter`。
2. `pipe_round_trip` 创建一个管道，在一个线程里写入 `data`，在主线程读取到 EOF，
   返回读到的全部字节。
3. 空数据、1 字节、1 MiB 数据都要能正确往返（写端关闭后读端要看到 EOF）。
4. 只能使用标准库（Rust 1.91）；不得使用 `unsafe`，不得引入外部 crate。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
