# 题目：标量的加减乘、Sum 与 Product

实现：

```rust
pub struct Scale(pub i64);

impl Scale {
    pub fn new(value: i64) -> Scale;
}
```

必须实现**全部**下列内容（少一个就编译失败）：

1. `Add`、`Mul`：`Scale op Scale`、`Scale op &Scale`、`&Scale op Scale`、`&Scale op &Scale`。
2. `AddAssign`、`MulAssign`：接受 `Scale` 和 `&Scale`。
3. `Sum`：`Iterator<Item = Scale>` 与 `Iterator<Item = &Scale>` 都能 `.sum::<Scale>()`；空迭代器得到 `Scale(0)`。
4. `Product`：同样支持 owned / borrowed，空迭代器得到 `Scale(1)`。

只使用标准库；不得使用 `unsafe`。
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
