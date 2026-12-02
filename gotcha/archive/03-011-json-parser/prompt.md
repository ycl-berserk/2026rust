# 题目：JSON 解析器与序列化器

实现：

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JsonError {
    pub offset: usize, // 0-based 字节偏移
}

pub fn parse(input: &str) -> Result<Value, JsonError>;
pub fn to_string(value: &Value) -> String;
```

## parse 规则

1. 支持标准 JSON 的空白：空格、`\t`、`\n`、`\r`。
2. 值：`null` / `true` / `false` / 数字 / 字符串 / 数组 / 对象。
3. 字符串：
   - 支持 `\"`、`\\`、`\/`、`\b`、`\f`、`\n`、`\r`、`\t`；
   - 支持 `\uXXXX`（大小写十六进制都行），代理对必须合并；
   - 未转义的 `U+0000..=U+001F` 控制字符是错误；
   - 单独的代理项是错误。
4. 数字：`-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?`；
   前导零（如 `01`）、`1.`、`.5`、`+1` 都是错误。
5. 对象：`{"key": value, ...}`；key 必须是字符串；**重复 key 全部保留，顺序不变**。
6. 数组：`[value, ...]`；允许空数组和空对象。
7. 顶层值之后只允许空白；有多余字符是错误。
8. 错误位置 `offset` 是**第一个不能继续匹配的字节偏移**；输入提前结束时等于 `input.len()`。
9. 不得 panic；不得使用 `unsafe`；只能使用标准库。

## to_string 规则

1. 紧凑输出，没有多余空格。
2. 对象保持 `Vec` 里的顺序；数组保持顺序。
3. 字符串按 parse 的转义规则重新转义：`"`、`\`、`\n`、`\r`、`\t`、`\b`、`\f`，
   其它 C0 控制字符写成 `\u00xx`（小写十六进制，4 位）；`/`、`U+007F`、非 ASCII 原样输出。
4. 数字用 Rust 的 `{}` 格式化；如果结果里没有 `.`、`e`、`E`，追加 `.0`
   （例如 `1.0` → `"1.0"`，`1.5` → `"1.5"`）。
5. 不得 panic；只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
