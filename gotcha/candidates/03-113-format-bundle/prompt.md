# 组合题：多个独立部分

> 下面每个部分都必须实现；隐藏测试逐部分检查，任何一处错误都会失败。


## 第 1 部分：金额格式化

# 题目：金额的 Display 格式化

实现一个表示“分”的金额类型，并手写 `Display`：

```rust
pub struct Money {
    // 字段自定
}

impl Money {
    pub fn new(cents: i64) -> Money;
    pub fn cents(&self) -> i64;
}

impl std::fmt::Display for Money { /* ... */ }
```

输出规则：

1. 把 `cents` 显示成“元.两位小数”：
   - `123` → `1.23`
   - `5` → `0.05`
   - `100` → `1.00`
   - `0` → `0.00`
   - `-5` → `-0.05`
   - `i64::MIN` 也必须能正常显示，不能溢出。
2. 必须支持 `Formatter` 的 **width / fill / align**，语义与 `Formatter::pad` 一致
   （默认右对齐）。例如：
   - `format!("{:>8}", Money::new(123))` → `"    1.23"`
   - `format!("{:<8}", Money::new(123))` → `"1.23    "`
   - `format!("{:^8}", Money::new(123))` → `"  1.23  "`
   - `format!("{:*>8}", Money::new(123))` → `"****1.23"`
3. 必须支持 `Formatter::sign_plus()`：非负数前加 `+`，负数仍然是 `-`。
   - `format!("{:+}", Money::new(123))` → `"+1.23"`
   - `format!("{:+}", Money::new(-123))` → `"-1.23"`
4. 整数部分必须使用逗号做千分位分组：
   - `123456789` → `1,234,567.89`
   - `100000` → `1,000.00`
   - `-123456789` → `-1,234,567.89`
5. 当使用 `0` 标志（`Formatter::sign_aware_zero_pad()` 为真）且没有显式指定 `align` 时，
   做**符号感知的零填充**（零补在符号之后、数字之前，并且仍然应用千分位）：
   - `format!("{:08}", Money::new(123))` → `"00001.23"`
   - `format!("{:08}", Money::new(-123))` → `"-0001.23"`
   - `format!("{:09}", Money::new(1234))` → `"000012.34"`
6. 不需要支持 precision。
7. 只能使用标准库；不得使用 `unsafe`。
8. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。

## 第 2 部分：JSON 转义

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

## 第 3 部分：字符簇前缀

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
