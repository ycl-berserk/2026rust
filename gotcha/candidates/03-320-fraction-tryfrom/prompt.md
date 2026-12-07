# 题目：拒绝零分母的分数转换

实现：

```rust
pub struct Fraction {
    pub numerator: i32,
    pub denominator: i32,
}
```

必须实现：

1. `TryFrom<(i32, i32)> for Fraction`，`Error = &'static str`。
2. `TryFrom<[i32; 2]> for Fraction`，`Error = &'static str`。

要求：

- 分母为 `0` 时返回 `Err`；
- 其它情况返回 `Ok(Fraction { numerator, denominator })`，**不要**约分；
- 错误文本自己决定，但必须是 `&'static str`。

只使用标准库；不得使用 `unsafe`。
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
