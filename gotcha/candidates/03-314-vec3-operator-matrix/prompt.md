# 题目：三维整数向量的完整运算符矩阵

实现：

```rust
pub struct Vec3 {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}

impl Vec3 {
    pub fn new(x: i64, y: i64, z: i64) -> Vec3;
}
```

必须实现**全部**下列运算符（少一个就编译失败）：

1. `Add`：`Vec3 + Vec3`、`Vec3 + &Vec3`、`&Vec3 + Vec3`、`&Vec3 + &Vec3`。
2. `Sub`：四种组合同上。
3. `Mul<i64>`：`Vec3 * i64`、`&Vec3 * i64`、`i64 * Vec3`、`i64 * &Vec3`。
4. `Neg`：`-Vec3`、`-&Vec3`。
5. `Sum`：`Iterator<Item = Vec3>` 和 `Iterator<Item = &Vec3>` 都能 `.sum::<Vec3>()`，空迭代器得到 `(0, 0, 0)`。
6. `AddAssign` / `SubAssign`：接受 `Vec3` 和 `&Vec3`。
7. `MulAssign<i64>`：`Vec3 *= i64`。
8. `Index<usize>` / `IndexMut<usize>`：下标 `0/1/2` 分别对应 `x/y/z`。

所有运算结果都是 `Vec3`；只使用标准库；不得使用 `unsafe`。
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
