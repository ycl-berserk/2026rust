# 题目：中位数（不能被 NaN 弄崩）

实现：

```rust
pub enum StatsError {
    Empty,
    NotANumber,
}

pub fn median(values: &mut [f64]) -> Result<f64, StatsError>
```

要求：

1. `values` 为空时返回 `Err(StatsError::Empty)`。
2. 只要有一个元素是 `NaN`，返回 `Err(StatsError::NotANumber)`，**不得 panic**（`f64` 的 `partial_cmp` 对 NaN 返回 `None`）。
3. 其余情况下，把 `values` **原地按升序排序**（允许修改切片），然后返回中位数：
   - 奇数个元素：返回正中间那个；
   - 偶数个元素：返回中间两个数的平均值。
4. 正负无穷大是合法值，正常参与排序与计算。
5. `StatsError` 必须 `#[derive(Debug, PartialEq)]`（隐藏测试要靠它比较）。
6. 只能使用标准库；不得使用 `unsafe`；不得 panic。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
