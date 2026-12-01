# 03-008：AI 为什么会错

## 题面要求

`collapse_spaces(&str) -> Cow<'_, str>`：折叠连续空白、去首尾空白；
**结果与输入逐字节相同时必须返回 `Cow::Borrowed`，且不得分配**。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
use std::borrow::Cow;

pub fn collapse_spaces(s: &str) -> Cow<'_, str> {
    let words: Vec<&str> = s.split_whitespace().collect();
    Cow::Owned(words.join(" "))          // ← 永远 Owned，还多分配一个 Vec
}
```

内容全对，但隐藏测试检查的是**返回值的变体**：

```text
thread 'already_normalized_is_borrowed_without_allocation' panicked at ...:
"a b" 没有变化，却返回了 Owned("a b")
```

即使改成 `if out == s { Cow::Borrowed(s) } else { ... }`，如果先构造了 `out`
再比较，仍然已经分配了——隐藏测试同时数分配次数，必须做到「没变化时一次都不分配」。

## 踩到的 Rust 概念

1. **`Cow<'a, str>` 的意义就是“能借就借”**：`Borrowed` 零拷贝，`Owned` 才分配。
   永远返回 `Owned` 就等于没用 `Cow`。
2. **借用检查**：`Cow::Borrowed(s)` 的生命周期来自入参，不需要复制；
   `Cow::Owned(String)` 拥有自己的缓冲区。
3. **`char::is_whitespace()` 不只有 ASCII 空格**：`\t`、`\n`、全角空格 `U+3000`
   都算空白，必须统一折叠成一个 ASCII 空格。
4. **先判断“是否已经规范”再决定分配**：可以在一次遍历里检查
   「首尾无空白、没有连续空白、空白字符全是 `' '`」，全是才借用。
5. **`split_whitespace` 会跳过首尾和连续空白**，正好用来生成折叠后的内容。

## 正确思路

```rust
pub fn collapse_spaces(s: &str) -> Cow<'_, str> {
    if is_normalized(s) {
        return Cow::Borrowed(s);       // 零分配
    }
    let mut out = String::with_capacity(s.len());
    for (index, word) in s.split_whitespace().enumerate() {
        if index > 0 {
            out.push(' ');
        }
        out.push_str(word);
    }
    Cow::Owned(out)
}
```

`is_normalized` 只做只读遍历，不分配。

## 基线实测

- 判定记录：`ai/result-run1.txt`、`ai/result-run2.txt`、`ai/result-run3.txt`
- 3 次结果：待网关恢复后补
