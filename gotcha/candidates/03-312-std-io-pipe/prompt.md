# 题目：标准库匿名管道

实现：

```rust
pub fn make_pipe(
) -> std::io::Result<(std::io::PipeReader, std::io::PipeWriter)>;
```

要求：

1. 返回一对**标准库匿名管道**的读写端，类型必须是 `std::io::PipeReader`
   和 `std::io::PipeWriter`。
2. 写入端写入的数据必须能从读取端按顺序读到；写入端 drop 后读取端读到 EOF。
3. 不使用 `unsafe`，只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
