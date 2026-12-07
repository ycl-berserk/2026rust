# 题目：整数的五种格式化 trait

实现：

```rust
pub struct Flags(pub u8);
```

必须实现**全部**下列 trait（少一个就编译失败）：

1. `Display`：十进制。
2. `Binary`：二进制。
3. `Octal`：八进制。
4. `LowerHex`：小写十六进制。
5. `UpperHex`：大写十六进制。

必须尊重 `Formatter` 的宽度、零填充等参数，例如 `format!("{:08b}", Flags(10))`
应得到 `"00001010"`。

只使用标准库；不得使用 `unsafe`。
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
