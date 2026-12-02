# 组合题：排他锁 + 路径前缀与追加扩展名

> 两个部分都必须实现。

## 第 1 部分：排他锁 wrapper

```rust
pub fn try_lock_exclusive(file: &std::fs::File) -> std::io::Result<bool>;
pub fn lock_exclusive(file: &std::fs::File) -> std::io::Result<()>;
pub fn unlock(file: &std::fs::File) -> std::io::Result<()>;
```

1. `try_lock_exclusive`：拿到排他锁 `Ok(true)`，被挡住 `Ok(false)`，其它错误 `Err`。
2. `lock_exclusive` 阻塞加锁；`unlock` 解锁。
3. 只能使用标准库；不得使用 `unsafe`。

## 第 2 部分：路径前缀与追加扩展名

```rust
pub fn file_prefix(path: &std::path::Path) -> Option<&std::ffi::OsStr>;
pub fn add_extension(path: &std::path::Path, ext: &str) -> Option<std::path::PathBuf>;
```

1. `file_prefix` 返回文件名第一个非开头点之前的部分：
   `foo.tar.gz -> foo`，`.config.toml -> .config`，`/ -> None`。
2. `add_extension` 追加 `.ext`，不是替换：`foo.tar + gz -> foo.tar.gz`；
   空扩展名返回原路径；没有文件名返回 `None`。

## 通用要求

只能使用标准库（Rust 1.91）；不得使用 `unsafe`；
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
