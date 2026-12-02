# 03-109：AI 为什么会错

## 题面要求

返回 `std::collections::hash_map::ExtractIf`，惰性抽取奇数 key；提前 drop 时保留剩余项。

## 为什么模型会错

`HashMap::extract_if` 是 **Rust 1.88（2025-06）** 才稳定的，
MiMo 截止 2024-12 不知道；而且它的签名是：

```rust
pub fn extract_if<F>(&mut self, pred: F) -> ExtractIf<'_, K, V, F, A>
where
    F: FnMut(&K, &mut V) -> bool,
```

注意 predicate 同时拿到 `&K` 和 `&mut V`，返回类型是 5 个泛型（含 allocator）。

## 常见错法

```rust
// 1) 用 retain 自己实现，返回 Vec 而不是 ExtractIf
map.retain(|key, _| key % 2 == 0);   // ← 不能惰性、签名不对

// 2) predicate 只写 &K
fn is_odd(key: &i32) -> bool { ... }  // ← 要求 (&K, &mut V)

// 3) 返回类型漏 allocator 泛型
```

## 正确思路

```rust
fn is_odd(key: &i32, _value: &mut i32) -> bool {
    key % 2 != 0
}

pub fn drain_odd(
    map: &mut HashMap<i32, i32>,
) -> std::collections::hash_map::ExtractIf<'_, i32, i32, fn(&i32, &mut i32) -> bool> {
    map.extract_if(is_odd)
}
```

`HashMap` 的迭代顺序本来就不确定，隐藏测试只检查集合内容，不检查顺序。

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补
