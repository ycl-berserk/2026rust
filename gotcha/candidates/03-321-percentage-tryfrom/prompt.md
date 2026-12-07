# 题目：带范围校验的百分比转换

实现：

```rust
pub struct Percentage(pub u8);
```

必须实现：

1. `TryFrom<i32> for Percentage`，`Error = &'static str`。
2. `TryFrom<&str> for Percentage`，`Error = &'static str`。

要求：

- 只接受 `0..=100`；
- `-1`、`101`、`i32::MIN/MAX`、非数字字符串都必须返回 `Err`；
- 错误文本自己决定，但必须是 `&'static str`。

只使用标准库；不得使用 `unsafe`。
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
