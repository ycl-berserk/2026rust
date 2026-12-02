# 03-107：AI 为什么会错

> **状态（2026-12-02）**：本题基线未翻车，未达到 A 的有效题标准。
> 下面保留的是设计时预期的错法，用于说明“这个 API 为什么可能难”，
> 不代表基线实际答错。

## 题面要求

`next_after(value, true)` 返回下一个更大的可表示 `f64`，`false` 返回下一个更小的；
要正确处理 `0.0`、`-0.0`、`INFINITY`、`NaN`、`MAX`。

## 为什么模型会错

`f64::next_up` / `next_down` 是 **Rust 1.86（2025-04）** 才稳定的，
MiMo 自报知识截止 2025-06-30；1.86 在截止前不久稳定，模型可能只记得旧写法。

没有 API 时，只能手写位运算：把 `to_bits()` 加/减 1，但要处理：

- `+0.0` 往下是 `-f64::from_bits(1)`（负的最小次正规数），不是 `-0.0`；
- `-0.0` 往上是 `f64::from_bits(1)`；
- `f64::MAX` 往上是 `INFINITY`；
- `INFINITY` 往上仍是 `INFINITY`；
- `NEG_INFINITY` 往下仍是 `NEG_INFINITY`；
- `NaN` 原样返回；
- 负数/正数的位模式方向相反。

模型很容易把 `0.0` 和 `-0.0` 当成同一个值，或者把 `MAX` 加 1 变成 `NaN`。

## 常见错法

```rust
// 1) 直接 value + f64::EPSILON —— 只对 1.0 附近成立
value + f64::EPSILON

// 2) 无脑 to_bits() + 1
f64::from_bits(value.to_bits() + 1)   // 负数方向反了，MAX 会变 NaN

// 3) 把 0.0 和 -0.0 混为一谈
```

## 正确思路

```rust
pub fn next_after(value: f64, toward_positive: bool) -> f64 {
    if toward_positive {
        value.next_up()
    } else {
        value.next_down()
    }
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt`
- 基线实际：1/1 `PASS`，本题未达标。
