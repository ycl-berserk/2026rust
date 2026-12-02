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
