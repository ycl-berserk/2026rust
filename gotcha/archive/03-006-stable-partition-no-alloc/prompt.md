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
