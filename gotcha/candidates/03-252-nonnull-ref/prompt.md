# 题目：从共享引用构造 NonNull

实现：

```rust
pub fn non_null_ref<T>(value: &T) -> std::ptr::NonNull<T>;
```

要求：

1. 返回的 `NonNull` 必须指向 `value` 本身，不能新建临时值。
2. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
3. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
