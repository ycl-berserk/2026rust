# 题目：累加器的运算符、Sum / Product / FromIterator

实现：

```rust
pub struct Acc(pub i64);

impl Acc {
    pub fn new(value: i64) -> Acc;
}
```

必须实现**全部**下列内容（少一个就编译失败）：

1. `Add`、`Mul`：`Acc op Acc`、`Acc op &Acc`、`&Acc op Acc`、`&Acc op &Acc`。
2. `AddAssign`、`MulAssign`：接受 `Acc` 和 `&Acc`。
3. `Sum`：`Iterator<Item = Acc>` 与 `Iterator<Item = &Acc>` 都能 `.sum::<Acc>()`，空迭代器得到 `Acc(0)`。
4. `Product`：同样支持 owned / borrowed，空迭代器得到 `Acc(1)`。
5. `FromIterator<i64>` 与 `FromIterator<&i64>`：`collect::<Acc>()` 等于把元素相加。

只使用标准库；不得使用 `unsafe`。
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
