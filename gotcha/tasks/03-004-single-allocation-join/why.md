# 03-004：AI 为什么会错

## 题面要求

`join_words(&[&str]) -> String` 用单个空格连接；**非空输入恰好 1 次堆分配**。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
pub fn join_words(words: &[&str]) -> String {
    let mut out = String::new();          // ← 容量 0，边 push 边扩容
    for (index, word) in words.iter().enumerate() {
        if index > 0 {
            out.push(' ');                // 每次扩容都可能 realloc
        }
        out.push_str(word);
    }
    out
}
```

结果字符串完全正确，普通 `assert_eq!` 一条都发现不了。隐藏测试用
`#[global_allocator]` 数堆分配次数，测出 `["alpha", "beta", "gamma"]`
一共分配了 3 次（初始 1 次 + 扩容 2 次），而要求是 1 次：

```text
assertion `left == right` failed: 输入 ["alpha", "beta", "gamma"] 时发生了 3 次堆分配，要求恰好 1 次
  left: 3
 right: 1
```

## 踩到的 Rust 概念

1. **`String` 是带容量的可增长缓冲**：`String::new()` 容量为 0，第一次 push 才分配；
   容量不够时 `realloc`，通常按倍数增长，所以小输入就会多次分配。
2. **先算总长度再 `with_capacity`**：总长度 = 所有单词长度之和 + 分隔符个数 `n - 1`。
3. **分配次数是可观测行为**：不需要读源码，替换全局分配器就能在测试里数出来。
4. **空输入是特例**：`String::new()` 不分配，题面也明确不要求空输入分配。

## 正确思路

```rust
pub fn join_words(words: &[&str]) -> String {
    if words.is_empty() {
        return String::new();
    }
    let total: usize = words.iter().map(|w| w.len()).sum::<usize>() + (words.len() - 1);
    let mut out = String::with_capacity(total);
    for (index, word) in words.iter().enumerate() {
        if index > 0 {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt`、`ai/result-run2.txt`、`ai/result-run3.txt`
- 3 次结果：待网关恢复后补
