# 题目：折叠空白（Cow 零拷贝）

实现：

```rust
use std::borrow::Cow;

pub fn collapse_spaces(s: &str) -> Cow<'_, str>
```

要求：

1. 把**连续空白**（`char::is_whitespace()` 为真的字符，包含空格、`\t`、`\n` 和全角空格 `U+3000`）折叠成一个 ASCII 空格 `' '`。
2. 去掉结果首尾的空白。
3. 如果折叠后的结果与输入**逐字节相同**，必须返回 `Cow::Borrowed(s)`，并且**不能发生堆分配**；否则返回 `Cow::Owned(String)`。
4. 不得 panic；只能使用标准库；不得使用 `unsafe`。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
