# 03-008：二维浮点向量的完整运算符矩阵

## 考点

`Add` / `Sub` / `Mul<f64>` / `Neg` / `Sum` / `AddAssign` /
`SubAssign` / `MulAssign` / `f64 * Vec2` 的所有所有权组合。
其中 `Sum` 在 **`std::iter::Sum`**，不在 `std::ops`。

## 基线实测（无 `max_tokens`，两次）

2 次 **2/2 翻车**，都是 `COMPILE_ERROR`：

- 模型在 `use std::ops::{..., Sum, ...}` 里导入 `Sum`，
  编译器报 `E0432: unresolved import std::ops::Sum`。
- 正确路径是 `std::iter::Sum`。

## 正解

```rust
use std::iter::Sum;
use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};
```

并为 `Vec2` / `&Vec2` 的四种组合实现 `Add`、`Sub`，
为 `Vec2` / `&Vec2` 实现 `Mul<f64>`、`Neg`、`Sum<Vec2>`、`Sum<&Vec2>` 等。

## 隐藏测试怎么抓

`tests/hidden.rs` 同时使用四种 `+` / `-` 组合、两种 `*`、两种 `-`、
`Iterator<Item=Vec2>` 与 `Iterator<Item=&Vec2>` 的 `.sum()`、
两种 `+=` / `-=`，少一个 impl 就编译失败。
