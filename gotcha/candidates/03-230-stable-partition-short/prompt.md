# 题目：原地稳定划分

实现：

```rust
pub fn stable_partition(values: &mut [i32], keep: impl Fn(i32) -> bool);
```

要求：

1. `keep` 返回 `true` 的元素全部排在前面，`false` 的排在后面。
2. 两组内部的相对顺序必须保持不变（稳定）。
3. 不得进行任何堆分配；只允许 O(1) 额外空间。
4. 不得 panic；不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
