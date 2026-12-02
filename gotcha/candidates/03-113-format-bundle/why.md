# 组合题：AI 为什么会错

> 本题由多个独立部分组成；任何一处错误都会让隐藏测试失败。


## 第 1 部分

# 03-002：AI 为什么会错

## 题面要求

`Money` 的 `Display` 要支持 width / fill / align / `+` 号、千分位、
符号感知的零填充，并且 `i64::MIN` 不能溢出。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
    let text = format!("{}.{:02}", self.cents / 100, self.cents % 100);
    f.pad(&text)          // ← 忽略 0 标志、千分位，负数取模还会错
}
```

具体会错在：

- `format!("{:08}", Money::new(123))` 得到 `"1.23    "`（补空格，不是 0）；
- `format!("{}", Money::new(123456789))` 得到 `"1234567.89"`（没有千分位）；
- `format!("{}", Money::new(i64::MIN))` 里 `-i64::MIN` 直接溢出 panic；
- 负数 `cents % 100` 得到负数，`{:02}` 输出 `-5` 而不是 `05`。

## 踩到的 Rust 概念

1. **`Formatter` 的 `0` 标志不是 `fill`**：它对应 `sign_aware_zero_pad()`，
   语义是“符号后补零”，和普通 fill 不同。
2. **`f.pad` 只处理 width / fill / align**：它不会自动加 `+`，也不会做千分位。
3. **`i64::MIN` 取绝对值会溢出**：必须用 `unsigned_abs()` 或先转 `i128`。
4. **整数除法/取模对负数的符号**：`-123 / 100 == -1`、`-123 % 100 == -23`；
   先把符号拆出来、用绝对值算元/分更稳。
5. **`sign_plus()`**：非负数要加 `+`，负数仍然是 `-`。

## 正确思路

```rust
let magnitude = self.cents.unsigned_abs();
let whole = group_digits(magnitude / 100);   // 每 3 位插逗号
let fraction = magnitude % 100;
let text = format!("{sign}{whole}.{fraction:02}");

if f.sign_aware_zero_pad() && f.align().is_none() {
    // 拆出符号，在符号后补 0，再交给 f.pad
}
f.pad(&text)
```

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补

## 第 2 部分

# 03-003：AI 为什么会错

## 题面要求

`escape` 要按 JSON 规则转义（包括 `\b`、`\f`、其它 C0 控制字符转成小写 `\u00xx`）；
`unescape` 要支持全部转义、`\uXXXX` 代理对、精确的字节偏移错误。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")          // ← 漏了 \r \t \b \f 和 \u00xx
}

// unescape：不处理代理对，错误一律 position = 0
Some('u') => {
    let digits: String = chars.by_ref().take(4).collect();
    let code = u32::from_str_radix(&digits, 16).unwrap();   // ← 非法输入直接 panic
    out.push(char::from_u32(code).unwrap());
}
```

隐藏测试会逐条抓：

- `escape("\u{08}")` 应该是 `"\\b"`，坏实现原样输出控制字符；
- `escape("\u{01}")` 应该是 `"\\u0001"`，坏实现原样输出；
- `unescape("\\uD83D\\uDE00")` 应该得到 `😀`，坏实现把高位代理单独 `char::from_u32`，
  返回 `None` 后 `unwrap` panic；
- `unescape("ab\\q")` 应该 `Err(position = 2)`，坏实现返回 `position = 0`。

## 踩到的 Rust 概念

1. **JSON 的转义集合不是“引号 + 反斜杠 + 换行”**：`\b`、`\f`、`\u00xx` 都是规范的一部分。
2. **`char` 是 Unicode 标量值**：代理项 `U+D800..=U+DFFF` 不是合法 `char`，
   必须把高低代理组合成 `0x10000 + ...` 再用 `char::from_u32`。
3. **字节偏移 vs 字符偏移**：`position` 是字节偏移，`你` 占 3 字节，
   `"你\\q"` 的错误位置是 3 而不是 1。
4. **`unwrap` 把可恢复错误变成 panic**：非法 `\u`、孤立代理、尾部反斜杠都必须返回 `Err`。

## 正确思路

按字符/字节同时扫描：普通字符直接拷贝；`\` 后按转义表处理；
`\u` 读 4 位十六进制，遇到高位代理再要求一个 `\uDC00..=\uDFFF`；
所有错误都返回带字节偏移的 `UnescapeError`。

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补

## 第 3 部分

# 03-005：AI 为什么会错

## 题面要求

按 cluster 截取前缀：CRLF 算一个、组合附加符附着、肤色修饰符附着、
ZWJ 序列算一个、区域指示符两两成对、开头附加符自成 cluster。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
pub fn prefix_clusters(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((index, _)) => &s[..index],
        None => s,
    }
}
```

这等价于“按 `char` 截取”，只对纯 ASCII / 普通汉字正确。隐藏测试会逐条抓：

- `"a\r\nb"` 的第二个 cluster 应该是 `"\r\n"`，坏实现会在 `\r` 后就切开；
- `"e\u{301}x"` 的第一个 cluster 应该是 `"e\u{301}"`，坏实现只返回 `"e"`；
- `"👍🏽"` 应该是一个 cluster，坏实现把肤色修饰符当成新字符；
- `"👨‍👩‍👧"` 应该是一个 cluster，坏实现按 ZWJ 切碎；
- `"🇨🇳🇺🇸"` 应该是两个 cluster（两两成对），坏实现按单个区域指示符切。

## 踩到的 Rust 概念

1. **`char` ≠ grapheme cluster**：一个用户看到的“字”可能由多个 `char` 组成
   （基字符 + 组合符、ZWJ 序列、国旗的两个区域指示符）。
2. **UTF-8 字节边界**：返回值必须是 `&str` 子切片，所有切点都要落在字符边界上。
3. **状态机扫描**：需要按规则判断“当前字符是开启新 cluster，还是附着到上一个”，
   不能只看 `nth`。
4. **CRLF 是两个字符一个 cluster**：`\r\n` 要一起消费。

## 正确思路

用一个 `index` 扫描字节，按优先级判断：

- `\r` 后跟 `\n` → 一起消费；
- 区域指示符 → 尝试配对下一个；
- 开头附加符 → 吞掉连续的附加符；
- 基字符 → 循环吞掉 extend / `U+200D` + 下一个字符。

每消费完一个 cluster 计数 +1，到 `n` 就返回 `&s[..index]`。

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补
