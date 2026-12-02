# 组合题：AI 为什么会错

> 本题由多个独立部分组成；任何一处错误都会让隐藏测试失败。


## 第 1 部分

# 03-006：AI 为什么会错

## 题面要求

`stable_partition` 与 `stable_sort` 都必须**原地、稳定、零堆分配**。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
pub fn stable_partition(values: &mut [i32], keep: impl Fn(i32) -> bool) {
    let mut front = Vec::new();
    let mut back = Vec::new();
    // ... 分到两个 Vec 再 copy 回去
}

pub fn stable_sort<T: Ord>(values: &mut [T]) {
    values.sort_unstable();          // ← 不稳定的排序
}
```

隐藏测试用 `#[global_allocator]` 数分配次数：

- `stable_partition` 里两个 `Vec` 会各分配一次，直接违反“零分配”；
- `stable_sort` 用 `sort_unstable` 虽然不分配，但相等元素会换位置，
  隐藏测试用 `Tagged { key, tag }` 检查同 key 元素的 tag 顺序，直接失败；
- 换成 `values.sort()` 则稳定，但标准库的稳定排序在元素较多时会分配临时缓冲区，
  同样过不了“零分配”。

## 踩到的 Rust 概念

1. **稳定 vs 不稳定**：`sort_unstable` 只保证有序，不保证相等元素的相对顺序；
   `sort` 稳定但可能分配。
2. **原地算法**：稳定划分可以用“写指针 + `rotate_right`”在 O(1) 额外空间完成；
   稳定排序可以用插入排序（O(n²) 但零分配、稳定）。
3. **分配是可观测的**：替换 `#[global_allocator]` 就能数出 `Vec::new` / `sort` 的临时分配。
4. **`slice::swap` / `rotate_right` 不分配**：它们是原地操作的基石。

## 正确思路

```rust
// 划分：把每个 keep 元素插到写指针位置
values[write..=read].rotate_right(1);

// 排序：插入排序
for index in 1..values.len() {
    let mut cursor = index;
    while cursor > 0 && values[cursor] < values[cursor - 1] {
        values.swap(cursor, cursor - 1);
        cursor -= 1;
    }
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补

## 第 2 部分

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
