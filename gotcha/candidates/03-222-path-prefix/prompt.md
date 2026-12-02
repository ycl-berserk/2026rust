# 题目：路径前缀与“追加”扩展名

实现：

```rust
pub fn file_prefix(path: &std::path::Path) -> Option<&std::ffi::OsStr>;
pub fn add_extension(path: &std::path::Path, ext: &str) -> Option<std::path::PathBuf>;
pub fn add_extension_in_place(path: &mut std::path::PathBuf, ext: &str) -> bool;
```

要求：

1. `file_prefix` 返回文件名中**第一个非开头点之前**的部分：
   - `foo.rs` → `foo`
   - `foo.tar.gz` → `foo`
   - `.config` → `.config`
   - `.config.toml` → `.config`
   - 没有文件名（如 `/`、`..`）→ `None`
2. `add_extension` 在文件名末尾**追加** `.ext`，不是替换已有扩展名：
   - `foo.tar` + `gz` → `foo.tar.gz`
   - `foo.tar.gz` + `zip` → `foo.tar.gz.zip`
   - `.config` + `bak` → `.config.bak`
   - `ext` 为空时返回原路径的拷贝。
   - 没有文件名时返回 `None`，不得 panic。
3. `add_extension_in_place` 原地追加，成功返回 `true`；没有文件名返回 `false`。
4. 不得 panic；不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。

