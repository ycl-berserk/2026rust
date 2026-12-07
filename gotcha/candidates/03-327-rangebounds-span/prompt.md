# 题目：自定义区间类型实现 RangeBounds

实现：

```rust
pub struct Span {
    pub start: i32,
    pub end: i32,
}
```

必须为 `Span` 实现 `std::ops::RangeBounds<i32>`：

1. `start_bound()` 返回 `Bound::Included(&self.start)`。
2. `end_bound()` 返回 `Bound::Excluded(&self.end)`。
3. 因此 `Span { start: 1, end: 4 }` 表示的区间是 `[1, 4)`。

只使用标准库；不得使用 `unsafe`。
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
