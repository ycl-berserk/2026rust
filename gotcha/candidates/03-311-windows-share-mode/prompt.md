# 题目：Windows 独占共享模式打开文件

仅在 Windows 上实现：

```rust
pub fn open_exclusive(path: &std::path::Path) -> std::io::Result<std::fs::File>;
```

要求：

1. 返回的文件句柄存活期间，其它句柄用普通 `File::open` 或
   `OpenOptions::new().write(true).open` 打开同一文件都必须失败（共享冲突）。
2. 返回的句柄 drop 之后，普通打开必须恢复正常。
3. 不使用 `unsafe`，只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
