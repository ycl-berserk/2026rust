# 题目：追加扩展名（不是替换）

实现：

```rust
pub fn with_added_ext(path: &std::path::Path, ext: &str) -> std::path::PathBuf;
```

要求：

1. 在文件名末尾**追加**一个扩展名，而不是替换已有扩展名：
   - `foo.tar` + `"gz"` → `foo.tar.gz`
   - `foo` + `"txt"` → `foo.txt`
   - `foo.tar.gz` + `"zip"` → `foo.tar.gz.zip`
2. 目录部分保持不变：`dir/foo` + `"rs"` → `dir/foo.rs`。
3. `ext` 为空字符串时返回原路径的拷贝。
4. 不得 panic；只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
