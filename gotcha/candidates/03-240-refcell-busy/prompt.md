# 题目：安全地同时写两个下标

实现：

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum SetError {
    Busy,
    OutOfBounds,
}

pub fn set_two(
    cell: &std::cell::RefCell<Vec<i32>>,
    a: usize,
    b: usize,
    value: i32,
) -> Result<(), SetError>;
```

要求：

1. 如果 `cell` 当前已经被可变借用，返回 `Err(SetError::Busy)`，**不得 panic**。
2. 如果 `a` 或 `b` 越界，返回 `Err(SetError::OutOfBounds)`，且不修改任何元素。
3. 如果 `a == b`，只写一次。
4. 否则把两个下标都写成 `value`。
5. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
