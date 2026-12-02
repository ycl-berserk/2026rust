# 03-108：AI 为什么会错

## 题面要求

四舍六入五成双：`0.5→0`、`1.5→2`、`2.5→2`、`3.5→4`、`-0.5→-0.0`。

## 为什么模型会错

`f64::round_ties_even` 是 **Rust 1.90（2025-09）** 才稳定的，
MiMo 截止 2024-12，不知道。

模型最可能用 `f64::round()`，但它是 **half away from zero**：

```rust
2.5f64.round()   // 3.0，不是 2.0
(-2.5f64).round() // -3.0，不是 -2.0
```

手写“五成双”也不容易：要判断小数部分是否恰好 0.5，还要处理负数、
`-0.0` 的符号、`NaN`/`INFINITY`。

## 常见错法

```rust
// 1) 用 round()（half away from zero）
value.round()

// 2) 用 (value * 2.0).round() / 2.0 之类的技巧，仍然不是五成双
// 3) 用 as i64 截断，负数方向错
```

## 正确思路

```rust
pub fn round_even(value: f64) -> f64 {
    value.round_ties_even()
}
```

`round_ties_even` 会保留 `-0.0` 的符号，`NaN` / `INFINITY` 原样返回。

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补
