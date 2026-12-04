# 题目：惰性单元值的窥视与可变初始化

实现：

```rust
pub fn peek<T, F: FnOnce() -> T>(cell: &std::cell::LazyCell<T, F>) -> Option<&T>;
pub fn init_mut<T, F: FnOnce() -> T>(cell: &mut std::cell::LazyCell<T, F>) -> &mut T;
```

要求：

1. `peek` 在尚未初始化时返回 `None`，并且绝不能调用初始化闭包；已初始化时返回 `Some`。
2. `init_mut` 在尚未初始化时调用初始化闭包并返回可变引用；已初始化时直接返回，不再次调用闭包。
3. 不使用 `unsafe`，只能使用标准库（Rust 1.100）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
