# 题目：条件取出并映射（失败放回）

实现：

```rust
pub fn next_if_map<I, R, F>(
    iter: &mut std::iter::Peekable<I>,
    f: F,
) -> Option<R>
where
    I: Iterator,
    F: FnOnce(I::Item) -> Result<R, I::Item>;
```

要求：

1. 若迭代器为空，返回 `None`。
2. 否则从迭代器取出下一个元素并交给 `f`：
   - `f` 返回 `Ok(r)`：该元素被消耗，返回 `Some(r)`。
   - `f` 返回 `Err(item)`：该元素必须放回，使之后调用 `next()` / `peek()` 最先看到的仍是它，并返回 `None`。
3. 不使用 `unsafe`，只能使用标准库（Rust 1.100）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
