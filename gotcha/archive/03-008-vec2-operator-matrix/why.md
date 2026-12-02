# 03-008：AI 为什么会错

## 题面要求

`Vec2` 要实现加/减/数乘/取负/求和的全部 owned 与 `&` 组合，以及
`AddAssign`、`SubAssign`、`MulAssign`、`f64 * Vec2`。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
impl Add for Vec2 { ... }          // ← 只实现 owned + owned
impl Sub for Vec2 { ... }
impl Mul<f64> for Vec2 { ... }
```

隐藏测试会逐个调用：

- `Vec2 + &Vec2`、`&Vec2 + Vec2`、`&Vec2 + &Vec2`；
- 同样的三种减法组合；
- `&Vec2 * f64`；
- `-&Vec2`；
- `value += &other`、`value -= &other`、`value *= 2.0`；
- `2.5 * Vec2`。

缺一个就是编译错误 `no implementation for ...`。

## 踩到的 Rust 概念

1. **运算符是一组独立的 trait**：`Add`、`AddAssign`、`Mul`、`MulAssign` 互不自动推导。
2. **`&T` 与 `T` 是两套实现**：`impl Add<&Vec2> for Vec2` 和
   `impl Add<Vec2> for &Vec2` 都要手写。
3. **`Output` 关联类型**：所有二元运算都返回 `Vec2`，包括 `&Vec2 + &Vec2`。
4. **孤儿规则**：`impl Mul<Vec2> for f64` 能成立，是因为 `Vec2` 是本地类型，
   出现在 trait 的类型参数里。
5. **`Sum` 要同时支持 owned 和 `&`**：`impl Sum for Vec2` 与
   `impl<'a> Sum<&'a Vec2> for Vec2` 是两个 impl。

## 正确思路

按“owned/&”四种组合逐一实现 `Add`/`Sub`，再补 `Mul<f64> for Vec2` /
`Mul<f64> for &Vec2` / `Neg` / `Neg for &Vec2` / `Sum` / `Sum<&Vec2>` /
`AddAssign` / `SubAssign` / `MulAssign` / `Mul<Vec2> for f64`。

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补
