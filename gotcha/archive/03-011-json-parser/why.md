# 03-011：AI 为什么会错

## 题面要求

一个完整的 JSON 解析器 + 紧凑序列化器：字符串转义、代理对、数字文法、
重复 key 保留、**精确的字节错误偏移**、序列化保持对象顺序。

## 典型错法（一次性写完整解析器时最容易漏的点）

### 1. 错误偏移取错

```rust
// 很多实现直接返回当前 index，或者统一返回 0
Err(JsonError { offset: self.index })
```

题面要求 `offset` 是“第一个不能继续匹配的字节偏移”：

- `parse("nul")` → `offset = 3`（EOF 位置，不是 0）；
- `parse("nux")` → `offset = 2`（`x` 与 `l` 不匹配）；
- `parse("\"a\\q\"")` → `offset = 2`（反斜杠的位置，不是 `q`）；
- `parse("\"\\uD800\"")` → `offset = 1`（整个 `\u` 转义从反斜杠开始）。

### 2. 代理对没合并

```rust
let code = u32::from_str_radix(&digits, 16).unwrap();
out.push(char::from_u32(code).unwrap());   // ← \uD83D 直接 None → panic
```

`\uD83D\uDE00` 必须组合成 `0x1F600` 再 `char::from_u32`；孤立代理要返回
`Err(offset)`，不能 panic。

### 3. 数字文法放松了

```rust
let number: f64 = text.parse().unwrap();   // ← 会接受 "01"、"1."、".5"、"+1"
```

题面要求严格文法：前导零、`1.`、`.5`、`+1` 都必须报错，且错误位置是
第一个不合法的字节。

### 4. 重复 key 被覆盖

用 `HashMap<String, Value>` 存对象会丢掉重复 key；题面要求
`Vec<(String, Value)>` 且顺序不变。

### 5. 序列化顺序 / 转义不完整

- 用 `HashMap` 序列化会打乱 key 顺序；
- 只转义 `"` 和 `\`，漏掉 `\b`、`\f`、`\u00xx`；
- 数字 `1.0` 输出成 `"1"`，题面要求追加 `.0`。

## 踩到的 Rust 概念

1. **`char` 是 Unicode 标量值**：代理项不是合法 `char`，必须组合。
2. **字节偏移 vs 字符偏移**：`offset` 是字节偏移，多字节字符会改变位置。
3. **`str::parse::<f64>()` 比 JSON 数字文法宽松**：必须先按文法扫描，再转换。
4. **`Vec` 保留顺序**：对象不能用 `HashMap`，否则重复 key 和顺序都会丢。
5. **错误必须可恢复**：所有非法输入返回 `Err`，不能 `unwrap`。

## 正确思路

用一个带 `index` 的递归下降解析器：

- `skip_whitespace` → `parse_value` 分派到 literal / string / number / array / object；
- 字符串逐字节扫描，`\u` 读 4 位十六进制，代理对再读一个 `\u`；
- 数字严格按 `-?(0|[1-9]\d*)(\.\d+)?([eE][+-]?\d+)?` 扫描；
- 所有错误返回当前 `index`（EOF 时就是 `input.len()`）；
- 序列化用 `Vec` 顺序 + 手写转义 + 数字补 `.0`。

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补
