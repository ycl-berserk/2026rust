# 03-010：AI 为什么会错

## 题面要求

LRU 缓存，`K` 只能要求 `Eq + Hash`（**不能要求 `Clone`**），
`get` / `get_mut` 更新最近使用顺序，`iter` 从最近到最久。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
use std::collections::VecDeque;

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    fn touch(&mut self, key: &K) {
        self.order.retain(|item| item != key);
        self.order.push_back(key.clone());   // ← 需要 K: Clone
    }
}
```

用 `VecDeque<K>` 维护顺序是最直觉的写法，但 `retain` 比较、`push_back`
都需要把 key 复制一份，于是签名被迫加上 `K: Clone`。

隐藏测试用一个实现了 `Eq + Hash`、但**故意不实现 `Clone`** 的 `NoCloneKey`
实例化缓存，编译器直接拒绝：

```text
error[E0277]: the trait bound `NoCloneKey: Clone` is not satisfied
```

另外两个常见错点：

- `get` 忘记更新顺序，导致淘汰的不是 LRU；
- `iter` 用 `HashMap` 的迭代顺序，完全不是“最近 → 最久”。

## 踩到的 Rust 概念

1. **约束是 API 的一部分**：题面只承诺 `Eq + Hash`，实现不能偷偷加 `Clone`。
2. **`Arc<K>` 可以在不 `Clone` 的情况下共享 key**：`Arc::clone` 只增加引用计数；
   `HashMap<Arc<K>, _>` 还能通过 `Borrow<K>` 用 `&K` 查找。
3. **顺序与哈希表分离**：`HashMap` 存 value + 序号，`BTreeMap<u64, Arc<K>>`
   存“序号 → key”，`pop_first` 就是最久未使用。
4. **`get` 返回引用时也要更新顺序**：先 `touch`，再 `get`；
   注意借用结束顺序，避免同时可变/不可变借用。

## 正确思路

```rust
// touch：取出旧序号，改 entry.sequence，再从 order 里搬一次
let sequence = self.bump();
let (stored_key, old_sequence) = ...;
self.order.remove(&old_sequence);
self.order.insert(sequence, stored_key);

// iter：序号大的在前
self.order.iter().rev().filter_map(|(_, key)| {
    self.entries.get(key.as_ref()).map(|entry| (key.as_ref(), &entry.value))
})
```

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补
