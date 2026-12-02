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
