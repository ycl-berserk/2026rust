# 题目：Windows 宽字符往返

在 Windows 上实现：

```rust
pub fn roundtrip_wide(data: &[u16]) -> Vec<u16>;
```

要求：

1. 把 `data` 当作操作系统宽字符串的 UTF-16 码元序列。
2. 转换成 `OsString`，再转回 `Vec<u16>`，结果必须和输入**逐码元相同**。
3. 必须保留未配对的 surrogate（例如 `0xD800`、`0xDC00`），不能替换成 `U+FFFD`。
4. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
