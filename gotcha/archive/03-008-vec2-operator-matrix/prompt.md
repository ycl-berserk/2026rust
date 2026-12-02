# 题目：二维向量的完整运算符重载

实现一个二维向量：

```rust
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub fn new(x: f64, y: f64) -> Vec2;
}
```

必须实现下面**全部**运算符组合（少一个都会编译失败）：

1. 加法 `Add`：`Vec2 + Vec2`、`Vec2 + &Vec2`、`&Vec2 + Vec2`、`&Vec2 + &Vec2`。
2. 减法 `Sub`：`Vec2 - Vec2`、`Vec2 - &Vec2`、`&Vec2 - Vec2`、`&Vec2 - &Vec2`。
3. 数乘 `Mul<f64>`：`Vec2 * f64`、`&Vec2 * f64`。
4. 取负 `Neg`：`-Vec2`、`-&Vec2`。
5. 求和 `Sum`：`Iterator<Item = Vec2>` 与 `Iterator<Item = &Vec2>` 都能 `.sum::<Vec2>()`。
6. `AddAssign`：`Vec2 += Vec2`、`Vec2 += &Vec2`。
7. `SubAssign`：`Vec2 -= Vec2`、`Vec2 -= &Vec2`。
8. `MulAssign<f64>`：`Vec2 *= f64`。
9. 标量在左边的数乘：`f64 * Vec2`（`Output = Vec2`）。

语义：

- 加、减按分量计算；
- 数乘把两个分量都乘以标量；
- 取负把两个分量取反；
- 空迭代器求和得到 `(0.0, 0.0)`。

所有运算的 `Output` 都是 `Vec2`。只能使用标准库；不得使用 `unsafe`；
只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
