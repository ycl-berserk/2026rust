# 03-007：AI 为什么会错

## 题面要求

严格的 `key = value` 配置解析：CRLF、注释、空白、重复 key 位置、
引号 value 与 `\"` / `\\` / `\n` / `\t` 转义、精确行号错误。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
let (key, value) = line.split_once('=').unwrap();       // ← 没有 = 时 panic
let value = value.trim_matches('"');                    // ← 不处理转义/闭引号后的字符
```

常见漏点：

- 用 `lines()` 时忘了 `\r`，`a=1\r` 的 value 变成 `"1\r"`；
- `trim_matches('"')` 会把 `"a"x` 误接受成 `a`；
- 不支持 `\"` / `\\` / `\n` / `\t`，或者非法转义直接 panic；
- 重复 key 用 `HashMap` 覆盖，丢掉了“第一次出现的位置”；
- 错误不返回 1-based 行号。

## 踩到的 Rust 概念

1. **`str::lines()` 会去掉 `\n` 但保留 `\r`**：CRLF 输入要显式 `strip_suffix('\r')`。
2. **引号解析要逐字符扫描**：不能简单 `trim_matches('"')`，
   否则 `"a"x`、`"a\"b"` 都会被误处理。
3. **转义是两字符序列**：`\` 后必须看下一个字符，非法组合返回错误。
4. **重复 key 的“位置”与“值”分开维护**：`Vec` 保序，找到已有 key 只更新 value。
5. **错误类型带行号**：所有解析错误都要带上 1-based `line`。

## 正确思路

```rust
let line = raw.strip_suffix('\r').unwrap_or(raw);
let line = trim_ascii_blank(line);
if line.is_empty() || line.starts_with('#') { continue; }

let Some((key, value)) = line.split_once('=') else {
    return Err(ConfigError { line: line_number });
};
let value = parse_value(value, line_number)?;   // 处理引号/转义
```

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补
