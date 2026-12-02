# 题目：同时拿到三个不相交的可变引用（Rust 1.86）

实现：

```rust
pub fn three_mut<T>(
    values: &mut [T],
    a: usize,
    b: usize,
    c: usize,
) -> Result<[&mut T; 3], std::slice::GetDisjointMutError>;
```

要求：

1. 如果 `a`、`b`、`c` **两两不同**且都小于 `values.len()`，返回
   `Ok([&mut values[a], &mut values[b], &mut values[c]])`（顺序与参数一致）。
2. 否则返回 `Err(std::slice::GetDisjointMutError)`，**不得 panic**。
3. 返回的三个可变引用必须能同时使用（不能靠 `unsafe` 绕过借用检查）。
4. 只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
