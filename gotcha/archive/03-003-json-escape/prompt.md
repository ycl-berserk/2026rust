# 题目：JSON 字符串转义与反转义

实现两个函数：

```rust
pub fn escape(s: &str) -> String;
pub fn unescape(s: &str) -> Result<String, UnescapeError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnescapeError {
    pub position: usize, // 0-based 字节偏移
}
```

## escape 规则

1. `"` → `\"`
2. `\` → `\\`
3. `\n` → `\n`（两个字符：反斜杠 + n）
4. `\r` → `\r`
5. `\t` → `\t`
6. `U+0008` → `\b`
7. `U+000C` → `\f`
8. 其它 `U+0000..=U+001F` → `\u00xx`，`xx` 是**小写**十六进制，固定 4 位
9. 其它所有字符原样输出（包括 `/`、`U+007F`、中文、emoji）

## unescape 规则

1. 支持 `\"`、`\\`、`\/`、`\b`、`\f`、`\n`、`\r`、`\t`。
2. 支持 `\uXXXX`（4 位十六进制，大小写都行）；代理对 `\uD800..=\uDBFF` + `\uDC00..=\uDFFF`
   必须合并成一个字符（例如 `\uD83D\uDE00` → `😀`）。
3. 以下情况返回 `Err(UnescapeError { position })`，**不得 panic**：
   - 非法转义（如 `\q`）；
   - `\u` 后面不足 4 位、或含非十六进制字符；
   - 单独的代理项（只有高位或只有低位）；
   - 字符串末尾只有反斜杠；
   - 输入里出现未转义的 `U+0000..=U+001F` 控制字符。
4. `position` 是**出错转义序列开头反斜杠的字节偏移**；对于未转义控制字符，
   `position` 是该控制字符本身的字节偏移。
5. 只能使用标准库；不得使用 `unsafe`。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
