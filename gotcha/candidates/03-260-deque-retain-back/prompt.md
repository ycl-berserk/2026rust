# 题目：只保留双端队列末尾的元素

实现：

```rust
pub fn retain_back<T>(deque: &mut std::collections::VecDeque<T>, len: usize);
```

要求：

1. 若 `len >= 当前长度`，不做任何事。
2. 否则丢弃前面的元素，只保留最后 `len` 个元素，顺序不变。
3. 不使用 `unsafe`，只能使用标准库（Rust 1.100）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
