# 题目：相邻两数之和（自定义迭代器）

实现一个惰性迭代器和一个构造函数：

```rust
pub struct PairSum<'a> {
    // 字段自定
}

impl<'a> Iterator for PairSum<'a> {
    type Item = i64;
    // ...
}

impl<'a> ExactSizeIterator for PairSum<'a> {}

pub fn pair_sums(values: &[i32]) -> PairSum<'_>
```

要求：

1. 依次产出 `values[0] + values[1]`、`values[2] + values[3]`、……；**末尾落单的元素直接忽略**。
2. 求和必须用 `i64` 计算：即使两个元素都是 `i32::MAX`，也不能溢出或 panic。
3. `Iterator::size_hint` 必须精确返回 `(剩余项数, Some(剩余项数))`；`ExactSizeIterator::len()` 也必须精确。未消费时、消费到一半时、消费完之后都要正确。
4. 迭代过程**不得发生堆分配**。
5. 不得 panic；只能使用标准库；不得使用 `unsafe`。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
