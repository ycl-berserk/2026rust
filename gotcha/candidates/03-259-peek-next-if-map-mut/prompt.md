# 题目：可变条件映射（失败保留修改）

实现：

```rust
pub fn next_if_map_mut<I, R, F>(
    iter: &mut std::iter::Peekable<I>,
    f: F,
) -> Option<R>
where
    I: Iterator,
    F: FnOnce(&mut I::Item) -> Option<R>;
```

要求：

1. 若迭代器为空，返回 `None`。
2. 否则把下一个元素以可变引用交给 `f`：
   - `f` 返回 `Some(r)`：该元素被消耗，返回 `Some(r)`。
   - `f` 返回 `None`：该元素放回，使之后 `next()` / `peek()` 最先看到的仍是它，并返回 `None`。
3. 放回的元素必须保留 `f` 对它的修改；不能丢弃修改，也不能克隆出一个新元素。
4. 不使用 `unsafe`，只能使用标准库（Rust 1.100）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
