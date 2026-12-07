# 题目：带闰年校验的日期转换

实现：

```rust
pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}
```

该类型必须 `#[derive(Debug, PartialEq, Eq)]`（隐藏测试会直接比较它）。

必须实现：

1. `TryFrom<(i32, u8, u8)> for Date`，`Error = &'static str`。
2. `TryFrom<[i32; 3]> for Date`，`Error = &'static str`。

要求：

- 年份范围 `1..=9999`，月份 `1..=12`，日期必须在当月合法范围内；
- 必须正确处理闰年：`2024-02-29` 合法，`2023-02-29` 非法；
- `2024-04-31`、月份 `0/13`、日期 `0` 都必须返回 `Err`；
- 错误文本自己决定，但必须是 `&'static str`。

只使用标准库；不得使用 `unsafe`。
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
