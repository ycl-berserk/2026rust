# 题目：按区间惰性抽取 BTreeSet 偶数

实现：

```rust
pub fn drain_range(
    set: &mut std::collections::BTreeSet<i32>,
    lo: i32,
    hi: i32,
) -> std::collections::btree_set::ExtractIf<
    '_,
    i32,
    std::ops::Range<i32>,
    fn(&i32) -> bool,
>;
```

要求：

1. 只处理 `[lo, hi)` 内的元素；区间外完全不动。
2. 惰性抽取区间内的偶数，按升序移除。
3. `lo >= hi` 时返回空迭代器，不删除任何元素，不得 panic。
4. 迭代器提前 drop 时，未访问的偶数必须留在 set 里。
5. 只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名；
   不要写文档注释或示例，保持实现精简。
