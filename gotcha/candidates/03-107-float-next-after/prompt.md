# 题目：浮点数的下一个可表示值（Rust 1.86）

实现：

```rust
pub fn next_after(value: f64, toward_positive: bool) -> f64;
```

要求：

1. `toward_positive == true` 时返回**大于 `value` 的最小可表示 `f64`**；
   为 `false` 时返回**小于 `value` 的最大可表示 `f64`**。
2. 要严格按 IEEE-754 的相邻值处理，包括：
   - `0.0` 往下是负的最小次正规数；
   - `-0.0` 往上是正的最小次正规数；
   - `1.0` 往上是 `1.0000000000000002`；
   - `f64::MAX` 往上是 `f64::INFINITY`；
   - `f64::INFINITY` 往上仍是 `f64::INFINITY`；
   - `f64::NEG_INFINITY` 往下仍是 `f64::NEG_INFINITY`；
   - `NaN` 返回 `NaN`。
3. 只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
