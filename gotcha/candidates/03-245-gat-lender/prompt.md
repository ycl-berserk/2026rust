# 题目：借用窗口的 Lender

实现：

```rust
pub trait Lender {
    type Item<'a>
    where
        Self: 'a;
    fn next(&mut self) -> Option<Self::Item<'_>>;
}

pub struct Windows<'a, T> {
    // 字段自定
}

impl<'a, T> Windows<'a, T> {
    pub fn new(data: &'a [T], width: usize) -> Self;
}

impl<'a, T> Lender for Windows<'a, T> {
    type Item<'b> = &'b [T]
    where
        Self: 'b;
}
```

要求：

1. 每次 `next` 返回长度为 `width` 的连续窗口，从下标 0 开始，每次右移一格。
2. 剩余元素不足 `width` 时返回 `None`。
3. `width == 0` 时直接返回 `None`，不得 panic。
4. 不能把数据复制到 `Vec`；返回的窗口必须借用原切片。
5. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
