# 零分配格式化包装与栈缓冲区写整数（FromFn / NumBuffer）

在 Rust 1.98 中用纯标准库实现以下函数（不得使用 `unsafe`）：

```rust
use core::fmt::NumBuffer;
use std::fmt::{self, Formatter, FromFn};

pub fn make_display<F>(f: F) -> FromFn<F>
where
    F: Fn(&mut Formatter<'_>) -> fmt::Result;

pub fn format_i128<'a>(n: i128, buf: &'a mut NumBuffer<i128>) -> &'a str;
```

## 要求

1. `make_display` 把闭包 `f` 包装成同时实现 `Display` 和 `Debug` 的 `std::fmt::FromFn<F>`。
2. `format_i128` 将十进制整数 `n` 零堆分配地格式化进 `buf` 并返回结果切片 `&'a str`，正确支持 `0`、负数、`i128::MIN` 与 `i128::MAX`。

只输出 `lib.rs`，只使用标准库，不得使用 `unsafe`。
