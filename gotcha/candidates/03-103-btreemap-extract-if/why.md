# 03-103：AI 为什么会错

> **状态（2026-12-02）**：本题基线未翻车，未达到 A 的有效题标准。
> 下面保留的是设计时预期的错法，用于说明“这个 API 为什么可能难”，
> 不代表基线实际答错。

## 题面要求

返回 `std::collections::btree_map::ExtractIf`，惰性抽取奇数 key，按 key 升序。

## 为什么模型会错

`BTreeMap::extract_if` 是 **Rust 1.91（2025-10）** 才稳定的，签名是：

```rust
pub fn extract_if<F, R>(&mut self, range: R, pred: F) -> ExtractIf<'_, K, V, R, F, A>
where
    R: RangeBounds<K>,
    F: FnMut(&K, &mut V) -> bool,
```

它同时带 **range** 和 **predicate**，返回类型有 6 个泛型参数（含 allocator）。
MiMo 自报知识截止 2025-06-30；1.91 的 API 在截止之后，模型很可能不知道。

## 常见错法

```rust
// 1) 用 retain 自己实现，返回 Vec 而不是 ExtractIf
map.retain(|key, _| key % 2 == 0);   // ← 不能惰性、签名不对

// 2) 以为和 Vec 一样只有 predicate
map.extract_if(is_odd)               // ← 少 range 参数

// 3) 返回类型只写 4 个泛型
// ExtractIf<'_, i32, i32, fn(...)>  ← 实际还要 R 和 allocator
```

## 正确思路

```rust
fn is_odd(key: &i32, _value: &mut i32) -> bool {
    key % 2 != 0
}

pub fn drain_odd(
    map: &mut BTreeMap<i32, i32>,
) -> std::collections::btree_map::ExtractIf<
    '_,
    i32,
    i32,
    std::ops::RangeFull,
    fn(&i32, &mut i32) -> bool,
> {
    map.extract_if(.., is_odd)
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt`
- 基线实际：1/1 `PASS`，本题未达标。
