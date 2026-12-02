# 03-009：AI 为什么会错

## 题面要求

`dedup_stable<T: PartialEq>`：保序去重、零分配、容量不变，
泛型 `T` **只能要求 `PartialEq`**。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
use std::collections::HashSet;

pub fn dedup_stable<T: PartialEq>(values: &mut Vec<T>) {
    let mut seen = HashSet::new();
    values.retain(|value| seen.insert(value));
}
```

这行代码连编译都过不了：`HashSet::insert` 要求 `T: Eq + Hash`，
而题面只给了 `T: PartialEq`。隐藏测试用一个只实现了 `PartialEq` 的 `NoTraits`
类型实例化，编译器直接报：

```text
error[E0277]: the trait bound `NoTraits: Hash` is not satisfied
```

即使把签名偷偷改成 `T: Eq + Hash`，`HashSet` 还会发生堆分配，
过不了计数分配器的 `0` 次断言；`Vec::retain` 也可能改变容量语义。

## 踩到的 Rust 概念

1. **泛型约束是 API 的一部分**：调用者只承诺 `PartialEq`，实现不能擅自要求 `Hash`。
2. **`HashSet` 需要 `Hash + Eq` 且会分配**：去重不一定非要用哈希表。
3. **原地压缩**：用写指针 + `contains`（O(n²)）或 `swap` 把保留元素前移，
   最后 `truncate`；`truncate` 不改变容量、不分配。
4. **`Vec::capacity` 与 `len` 的区别**：`truncate` 只改 `len`，容量保持不变。

## 正确思路

```rust
pub fn dedup_stable<T: PartialEq>(values: &mut Vec<T>) {
    let mut write = 0;
    for read in 0..values.len() {
        if !values[..write].contains(&values[read]) {
            values.swap(write, read);
            write += 1;
        }
    }
    values.truncate(write);
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补
