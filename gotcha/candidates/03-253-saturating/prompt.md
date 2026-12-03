# 题目：饱和求和/乘积

实现：

```rust
pub fn sum_saturating(values: &[i32]) -> i32;
pub fn product_saturating(values: &[i32]) -> i32;
```

要求：

1. 分别计算所有元素的 sum / product。
2. 溢出时饱和到 `i32::MIN` 或 `i32::MAX`，不得 panic，也不得回绕。
3. 空切片的 sum 为 `0`，product 为 `1`。
4. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
