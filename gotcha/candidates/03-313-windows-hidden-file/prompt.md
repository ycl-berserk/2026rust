# 题目：创建带隐藏属性的 Windows 文件

仅在 Windows 上实现：

```rust
pub fn create_hidden(path: &std::path::Path) -> std::io::Result<()>;
```

要求：

1. 创建（已存在则截断）文件，写入字节 `b"secret"`。
2. 文件必须带 Windows 的 **hidden 属性**（属性位 `0x2`）。
3. 用标准库读取该文件的属性时，`file_attributes() & 0x2` 必须非零。
4. 不使用 `unsafe`，只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
