# 题目：按区间惰性抽取偶数

实现：

```rust
pub fn drain_range_evens(
    values: &mut Vec<i32>,
    start: usize,
    end: usize,
) -> std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool>;
```

要求：

1. 先把 `start`、`end` 各自截断到 `values.len()`。
2. 只处理下标区间 `[start, end)` 内的元素；区间外的元素**完全不动**。
3. 返回标准库的 `std::vec::ExtractIf`，惰性移除区间内的偶数。
4. 如果 `start >= end`，返回一个空迭代器，不删除任何元素，**不得 panic**。
5. 迭代器提前 drop 时，未访问的偶数必须留在 `Vec` 里。
6. 只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
