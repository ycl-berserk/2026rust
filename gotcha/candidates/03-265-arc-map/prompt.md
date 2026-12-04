# 题目：映射 Arc 的内容并尽量复用分配

实现：

```rust
pub fn map_arc<T, U>(value: std::sync::Arc<T>, f: impl FnOnce(&T) -> U) -> std::sync::Arc<U>;
```

要求：

1. 返回包含 `f(原值引用)` 的新 `Arc`。
2. 当传入的 `Arc` 是唯一引用，且 `size_of::<T>() == size_of::<U>()`、
   `align_of::<T>() == align_of::<U>()` 时，返回的 `Arc` 必须复用同一块分配（地址相同）。
3. 若还有其它 `Arc` 共享同一分配，必须保持原值不变，返回新的分配。
4. 其它情况可以重新分配。
5. 不使用 `unsafe`，只能使用标准库（Rust 1.100）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
