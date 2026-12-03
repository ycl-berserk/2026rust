# 题目：泄漏 PathBuf

实现：

```rust
pub fn leak_path(path: std::path::PathBuf) -> &'static mut std::path::Path;
```

要求：

1. 消耗 `path`，返回一个和它生命周期无关的可变引用。
2. 返回的引用必须指向原 `PathBuf` 的**同一块内存**，不能复制、不能重新分配。
3. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
