# 组合题：多个独立部分

> 下面每个部分都必须实现；隐藏测试逐部分检查，任何一处错误都会失败。


## 第 1 部分：零分配稳定划分/排序

# 题目：零分配的稳定划分与稳定排序

实现两个原地算法：

```rust
pub fn stable_partition(values: &mut [i32], keep: impl Fn(i32) -> bool);
pub fn stable_sort<T: Ord>(values: &mut [T]);
```

## stable_partition

1. 调用后，所有让 `keep` 返回 `true` 的元素排在前面，其余排在后面。
2. 两组的相对顺序都必须保持不变（稳定）。
3. 不得发生任何堆分配；只能使用 O(1) 额外空间。

## stable_sort

1. 按 `Ord` 升序排序。
2. 必须**稳定**：比较相等的元素保持原来的相对顺序。
3. 不得发生任何堆分配；只能使用 O(1) 额外空间。
4. `T` 不能带 `Clone` / `Copy` 之外的额外约束（只能要求 `Ord`）。

## 通用要求

- 两个函数都不得 panic（任意长度输入，包括空切片）。
- 只能使用标准库；不得使用 `unsafe`。
- 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。

## 第 2 部分：无 Clone LRU

# 题目：不要求 Clone 的 LRU 缓存

实现一个 LRU（最近最少使用）缓存：

```rust
pub struct LruCache<K, V> {
    // 字段自定
}

impl<K: Eq + std::hash::Hash, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> LruCache<K, V>;
    pub fn capacity(&self) -> usize;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn get(&mut self, key: &K) -> Option<&V>;
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V>;
    pub fn peek(&self, key: &K) -> Option<&V>;
    pub fn put(&mut self, key: K, value: V) -> Option<V>;
    pub fn remove(&mut self, key: &K) -> Option<V>;
    pub fn clear(&mut self);
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_;
}
```

要求：

1. `get` / `get_mut` 命中时把该 key 标记为“最近使用”；`peek` 不改变顺序。
2. `put`：
   - key 已存在：替换 value，标记为最近使用，返回旧 value；
   - key 不存在且未满：插入；
   - key 不存在且已满：先淘汰最久未使用的 key，再插入，返回 `None`。
3. `capacity == 0` 时：`put` 不存储，直接返回 `Some(value)`；`len()` 为 0；`iter()` 为空。
4. `iter()` 的顺序是**从最近使用到最久未使用**。
5. `K` 只能要求 `Eq + Hash`：**不得要求 `Clone` / `Ord` / `Debug`**；
   `V` 不得要求任何额外约束。
6. 不得 panic；只能使用标准库；不得使用 `unsafe`。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
