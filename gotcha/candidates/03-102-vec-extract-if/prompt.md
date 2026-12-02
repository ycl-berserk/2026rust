# 题目：惰性抽取偶数（Rust 1.91 的 `Vec::extract_if`）

实现：

```rust
pub fn drain_evens(values: &mut Vec<i32>) -> std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool>;
```

要求：

1. 返回值必须是标准库的 `std::vec::ExtractIf`（不能自己包一层 `impl Iterator`）。
2. 迭代器**惰性**地抽取偶数：每 `next()` 一次，从 `values` 中移除一个偶数并返回它。
3. 没被迭代到的偶数、以及所有奇数，都留在 `values` 里；如果迭代器提前 drop，
   剩余偶数不能被删除。
4. 空 `Vec`、没有偶数、全部是偶数都要正确。
5. 只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
