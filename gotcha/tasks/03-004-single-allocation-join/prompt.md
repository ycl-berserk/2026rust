# 题目：只用一次堆分配拼接单词

实现下面这个函数：

```rust
pub fn join_words(words: &[&str]) -> String
```

要求：

1. 用**一个 ASCII 空格**把 `words` 里的单词依次连接起来；`words` 为空时返回空字符串。
2. 对**非空输入**，整个调用过程中（包括创建返回的 `String`）**必须恰好发生 1 次堆分配**。不允许先 `String::new()` 再边 push 边扩容，也不允许先拼接再 `clone`。
3. 空输入不要求发生分配。
4. 只能使用标准库；不得使用 `unsafe`；不得 panic。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
