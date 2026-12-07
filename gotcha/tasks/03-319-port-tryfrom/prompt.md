# 题目：带校验的端口号转换

实现：

```rust
pub struct Port(pub u16);
```

该类型必须 `#[derive(Debug, PartialEq, Eq)]`（隐藏测试会直接比较它）。

必须实现：

1. `TryFrom<&str> for Port`，`Error = &'static str`。
2. `TryFrom<u32> for Port`，`Error = &'static str`。

要求：

- 只接受 `1..=65535` 的端口号，返回 `Ok(Port(n))`；
- `0`、`65536`、非数字字符串都必须返回 `Err`；
- 错误文本自己决定，但必须是 `&'static str`。

只使用标准库；不得使用 `unsafe`。
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
