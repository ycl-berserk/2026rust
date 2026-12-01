# 03-007：AI 为什么会错

## 题面要求

`median(&mut [f64]) -> Result<f64, StatsError>`：空切片 `Err(Empty)`；
含 `NaN` 返回 `Err(NotANumber)` 而不是 panic；否则原地升序排序后取中位数。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
values.sort_by(|a, b| a.partial_cmp(b).unwrap());   // ← NaN 时 unwrap(None)
```

这是 Rust 里排序 `f64` 的“经典写法”，对普通数完全正确，但 `f64` 的
`partial_cmp` 对 `NaN` 返回 `None`：

```text
thread 'nan_is_reported_not_panicked' panicked at ...:
called `Option::unwrap()` on a `None` value
```

题面明确要求 NaN 是**可报告的错误**，不是 panic。

## 踩到的 Rust 概念

1. **`NaN` 与任何值都不相等，也不可比**：`partial_cmp(NaN, x) == None`，
   所以 `f64` 只实现 `PartialOrd`，不实现 `Ord`。
2. **`sort_by` 的比较器必须给出全序**：对 NaN 返回 `None` 后再 `unwrap`，
   就是把“不可比”变成了 panic。
3. **`f64::total_cmp`**：按 IEEE-754 位模式给出全序，NaN 也有确定位置，
   是排序浮点数的推荐做法。
4. **先验证再排序**：题面要求遇到 NaN 返回 `Err`，所以应在排序前
   `values.iter().any(|v| v.is_nan())`。
5. **偶数长度取中间两数平均**，奇数取正中间；空切片必须先处理，否则下标越界。

## 正确思路

```rust
pub fn median(values: &mut [f64]) -> Result<f64, StatsError> {
    if values.is_empty() {
        return Err(StatsError::Empty);
    }
    if values.iter().any(|value| value.is_nan()) {
        return Err(StatsError::NotANumber);
    }
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        Ok(values[middle])
    } else {
        Ok((values[middle - 1] + values[middle]) / 2.0)
    }
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt`、`ai/result-run2.txt`、`ai/result-run3.txt`
- 3 次结果：待网关恢复后补
