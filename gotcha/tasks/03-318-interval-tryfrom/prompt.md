# 题目：带校验的区间转换

实现：

```rust
pub struct Interval {
    pub start: i32,
    pub end: i32,
}
```

该类型必须 `#[derive(Debug, PartialEq, Eq)]`（隐藏测试会直接比较它）。

必须为 `Interval` 实现：

1. `TryFrom<(i32, i32)>`，`Error = &'static str`。
2. `TryFrom<[i32; 2]>`，`Error = &'static str`。

要求：

- `start <= end` 时返回 `Ok(Interval { start, end })`；
- `start > end` 时返回 `Err`，错误文本自己决定，但必须是 `&'static str`；
- `(1, 1)` 和 `[1, 1]` 都必须成功。

只使用标准库；不得使用 `unsafe`。
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
