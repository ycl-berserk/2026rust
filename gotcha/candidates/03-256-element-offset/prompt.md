# 题目：按地址定位切片元素

实现：

```rust
pub fn element_offset<T>(slice: &[T], element: &T) -> Option<usize>;
```

要求：

1. 仅当 `element` 指向 `slice` 中某个元素本身（同一个元素、同一地址）时，返回它的下标。
2. 若 `element` 与某个元素值相等、但并不是 `slice` 里的那个元素（独立对象），返回 `None`；若不在 `slice` 范围内，也返回 `None`。
3. 对零大小类型（`size_of::<T>() == 0`）必须 panic。
4. 不使用 `unsafe`，只能使用标准库（Rust 1.100）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
