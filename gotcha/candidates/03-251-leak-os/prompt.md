# 题目：泄漏 OsString

实现：

```rust
pub fn leak_os(value: std::ffi::OsString) -> &'static mut std::ffi::OsStr;
```

要求：

1. 消耗 `value`，返回一个和它生命周期无关的可变引用。
2. 返回的引用必须指向原 `OsString` 的**同一块内存**，不能复制、不能重新分配。
3. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
