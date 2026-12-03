# 题目：文件名前缀（第一个点）

实现：

```rust
pub fn file_prefix(path: &std::path::Path) -> Option<String>;
```

要求：

1. 返回文件名中**第一个非开头点之前**的部分：
   - `foo.rs` → `"foo"`
   - `foo.tar.gz` → `"foo"`
   - `.config` → `".config"`
   - `.config.toml` → `".config"`
   - `/`、`..` → `None`
2. 文件名不是合法 UTF-8 时返回 `None`。
3. 不得 panic；不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
