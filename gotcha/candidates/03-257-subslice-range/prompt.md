# 题目：连续子切片在父切片中的范围（按地址）

实现：

```rust
pub fn subslice_range<T>(parent: &[T], sub: &[T]) -> Option<std::ops::Range<usize>>;
```

要求：

1. 仅当 `sub` 是 `parent` 内部一段连续、按元素大小对齐的子切片（同一块内存）时，返回它在 `parent` 中的下标范围 `start..end`。
2. 若 `sub` 的内容与 `parent` 中某段相同、但来自别的分配（按值相等但不是同一块内存），返回 `None`。
3. 零大小类型（`size_of::<T>() == 0`）必须 panic。
4. 本题只考虑非空 `sub`；空切片的行为不作要求。
5. 不使用 `unsafe`，只能使用标准库（Rust 1.100）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
