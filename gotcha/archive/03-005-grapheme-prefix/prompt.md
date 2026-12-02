# 题目：按完整规则切分字符簇

实现：

```rust
pub fn prefix_clusters(s: &str, n: usize) -> &str
```

一个**字符簇（cluster）**由“基字符 + 后续附加部分”组成。本题采用下面的简化规则（全部要实现）：

1. **CRLF**：`\r\n` 两个字符算一个 cluster；单独的 `\r` 或 `\n` 各自算一个 cluster。
2. **组合附加符**：下面这些字符会附着到前一个 cluster：
   - `U+0300..=U+036F`
   - `U+1AB0..=U+1AFF`
   - `U+20D0..=U+20FF`
   - `U+FE20..=U+FE2F`
3. **Emoji 肤色修饰符**：`U+1F3FB..=U+1F3FF` 附着到前一个 cluster。
4. **ZWJ 序列**：`U+200D`（零宽连接符）附着到前一个 cluster，并且它后面的**一个字符**也附着到同一个 cluster。
   例如 `👨👩👧` 是一个 cluster。
5. **区域指示符**：`U+1F1E6..=U+1F1FF` 每两个连续字符组成一个 cluster（国旗）；
   落单的一个区域指示符自己算一个 cluster。
6. 如果字符串以附加类字符（组合符 / 肤色修饰符 / ZWJ）开头，它们先组成一个 cluster，
   直到遇到下一个基字符。

要求：

- 返回 `s` 的前 `n` 个 cluster；cluster 不足 `n` 时返回整个 `s`。
- 返回值必须是 `s` 的借用，不能分配新的 `String`。
- 对任意 `s`、任意 `n` 都不得 panic（包括 `n == 0`、`n` 超大、多字节字符）。
- 只能使用标准库；不得使用 `unsafe`。
- 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
