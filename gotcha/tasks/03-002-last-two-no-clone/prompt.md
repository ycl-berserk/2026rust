# 题目：取最后两个元素

实现下面这个函数：

```rust
pub fn last_two<T>(values: Vec<T>) -> Option<(T, T)>
```

要求：

1. 如果 `values` 的长度小于 2，返回 `None`。
2. 否则返回 `Some((倒数第二个元素, 最后一个元素))`，顺序不能反。
3. 必须把元素的所有权从 `Vec` 里移出来交给调用者；**不允许 clone**。
4. 泛型参数 `T` **不能带任何 trait 约束**：`T: Clone`、`T: Copy`、`T: Default`、`T: Debug`、`T: PartialEq` 全都不行，签名必须保持 `last_two<T>`。
5. 不得 panic；只能使用标准库；不得使用 `unsafe`。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
