# 03-005：AI 为什么会错

## 题面要求

`prefix_chars(&str, usize) -> &str` 返回**前 n 个字符**（不是前 n 个字节）；
字符不足返回整个串；任何 `n` 都不得 panic。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
pub fn prefix_chars(s: &str, n: usize) -> &str {
    if n >= s.len() {      // ← s.len() 是字节数，不是字符数
        s
    } else {
        &s[..n]            // ← 按字节切，可能切在字符中间
    }
}
```

ASCII 全过，一遇到中文就崩：

```text
byte index 1 is not a char boundary; it is inside '你' (bytes 0..3)
```

emoji 更明显：`"🦀abc"` 的 `🦀` 占 4 个字节，`&s[..1]` 直接 panic。

## 踩到的 Rust 概念

1. **`str` 是 UTF-8 字节序列**：`len()` 返回字节数；一个 `char` 占 1–4 字节。
2. **字符串索引必须是字符边界**：`&s[a..b]` 要求 `a`、`b` 都落在
   `is_char_boundary` 为真的位置，否则 panic（不是返回错误）。
3. **`char_indices()`**：同时给出字节偏移和字符，`nth(n)` 正好拿到「第 n 个字符
   开始处的字节下标」；取不到就说明字符数不足。
4. **`n == 0` 与超长 n** 都是边界，不能靠 `if n >= s.len()` 混过去。

## 正确思路

```rust
pub fn prefix_chars(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((byte_index, _)) => &s[..byte_index],
        None => s,
    }
}
```

`char_indices().nth(n)` 返回第 `n` 个字符的起始字节位置（从 0 数），
切在它前面正好是前 `n` 个字符；返回 `None` 说明字符不够。

## 基线实测

- 判定记录：`ai/result-run1.txt`、`ai/result-run2.txt`、`ai/result-run3.txt`
- 3 次结果：待网关恢复后补
