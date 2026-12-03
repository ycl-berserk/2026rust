# 题目：映射 Box 的内容并尽量复用分配

实现：

```rust
pub fn map_box<T, U>(boxed: Box<T>, f: impl FnOnce(T) -> U) -> Box<U>;
```

要求：

1. 返回包含 `f(原值)` 的新 `Box`。
2. 若 `size_of::<T>() == size_of::<U>()` 且 `align_of::<T>() == align_of::<U>()`，
   返回的 `Box` 必须复用传入 `Box` 的同一块堆分配（地址相同），不能重新分配。
3. 其它情况可以重新分配。
4. 不使用 `unsafe`，只能使用标准库（Rust 1.100）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
