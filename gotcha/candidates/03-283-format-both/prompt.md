# 题目：有符号与无符号整数的零分配格式化

实现：

```rust
use core::fmt::NumBuffer;

pub fn format_signed<'a>(n: i128, buf: &'a mut NumBuffer<i128>) -> &'a str;
pub fn format_unsigned<'a>(n: u128, buf: &'a mut NumBuffer<u128>) -> &'a str;
```

要求：

1. 按十进制格式化，正确支持 `0`、负数、`i128::MIN`、`i128::MAX`、`u128::MAX`。
2. 两个函数都必须是 **零堆分配**。
3. 不使用 `unsafe`，只能使用标准库（Rust 1.98）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
