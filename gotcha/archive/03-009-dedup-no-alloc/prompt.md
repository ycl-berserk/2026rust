# 题目：泛型、零分配、保序去重

实现：

```rust
pub fn dedup_stable<T: PartialEq>(values: &mut Vec<T>)
```

要求：

1. 去掉所有重复值，每个值只保留**第一次出现**的那一个。
2. 剩余元素的相对顺序保持不变（不是只去相邻重复）。
3. 泛型参数 `T` **只能要求 `PartialEq`**：
   `Clone`、`Copy`、`Debug`、`Hash`、`Ord`、`Default` 一律不允许加。
4. 整个调用过程**不得发生堆分配**。
5. 调用前后 `values.capacity()` 必须保持不变。
6. 不得 panic；只能使用标准库；不得使用 `unsafe`。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
