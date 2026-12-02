# 题目：按区间惰性抽取 BTreeMap 奇数 key

实现：

```rust
pub fn drain_range(
    map: &mut std::collections::BTreeMap<i32, i32>,
    lo: i32,
    hi: i32,
) -> std::collections::btree_map::ExtractIf<
    '_,
    i32,
    i32,
    std::ops::Range<i32>,
    fn(&i32, &mut i32) -> bool,
>;
```

要求：

1. 只处理 key 在 `[lo, hi)` 内的项；区间外的项**完全不动**。
2. 惰性抽取其中的奇数 key：每 `next()` 一次，按 key 升序移除并返回一个 `(key, value)`。
3. 区间内的偶数 key 保留。
4. `lo >= hi` 时返回空迭代器，不删除任何项，**不得 panic**。
5. 迭代器提前 drop 时，未访问的奇数项必须留在 map 里。
6. 只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
