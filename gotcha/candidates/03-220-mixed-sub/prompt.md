# 题目：无符号整数与有符号整数的减法

实现：

```rust
pub const fn checked_sub_u64(a: u64, b: i64) -> Option<u64>;
pub const fn saturating_sub_u64(a: u64, b: i64) -> u64;
pub const fn wrapping_sub_u64(a: u64, b: i64) -> u64;
pub const fn overflowing_sub_u64(a: u64, b: i64) -> (u64, bool);
pub const fn checked_signed_diff_u64(a: u64, b: u64) -> Option<i64>;
```

要求：

1. 行为与 Rust 1.90/1.91 标准库的 `u64::checked_sub_signed`、
   `saturating_sub_signed`、`wrapping_sub_signed`、`overflowing_sub_signed`、
   `checked_signed_diff` 完全一致。
2. 五个函数都必须是 `const fn`，能在 `const` 上下文调用。
3. 不得 panic。`checked_*` 溢出返回 `None`；`saturating_*` 饱和到 `0` 或 `u64::MAX`；
   `wrapping_*` 按 2^64 回绕；`overflowing_*` 返回结果和是否溢出。
4. `checked_signed_diff_u64(a, b)` 计算 `a - b`，结果必须落在 `i64` 范围；
   差值超出 `i64` 时返回 `None`。
5. 只能使用标准库；不得使用 `unsafe`。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名；
   不要写文档注释或示例，保持实现精简。
