# 题目：惰性抽取 BTreeMap 的奇数 key（Rust 1.91）

实现：

```rust
pub fn drain_odd(
    map: &mut std::collections::BTreeMap<i32, i32>,
) -> std::collections::btree_map::ExtractIf<
    '_,
    i32,
    i32,
    std::ops::RangeFull,
    fn(&i32, &mut i32) -> bool,
>;
```

要求：

1. 返回值必须是标准库的 `std::collections::btree_map::ExtractIf`（不能自己包一层）。
2. 惰性抽取 key 为奇数的项：每 `next()` 一次，按 **key 升序** 移除并返回一个 `(key, value)`。
3. 没被迭代到的奇数项、以及所有偶数项，都留在 map 里；迭代器提前 drop 时不能删除剩余项。
4. 空 map、没有奇数、全部奇数都要正确。
5. 只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
