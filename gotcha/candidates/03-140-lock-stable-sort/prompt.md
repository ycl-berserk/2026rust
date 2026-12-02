# 组合题：多个独立部分

> 每个部分都必须实现；任何一处错误都会让隐藏测试失败。


## 第 1 部分（gotcha/tasks/03-122-lock-shared）

# 题目：共享锁与排他锁

实现：

```rust
pub fn try_lock_shared(file: &std::fs::File) -> Result<bool, std::io::Error>;
pub fn try_lock_exclusive(file: &std::fs::File) -> Result<bool, std::io::Error>;
pub fn lock_shared(file: &std::fs::File) -> Result<(), std::io::Error>;
pub fn unlock(file: &std::fs::File) -> Result<(), std::io::Error>;
```

要求：

1. `try_lock_shared`：拿到共享锁返回 `Ok(true)`；被排他锁挡住返回 `Ok(false)`；其它错误 `Err`。
2. `try_lock_exclusive`：拿到排他锁返回 `Ok(true)`；被任何锁挡住返回 `Ok(false)`；其它错误 `Err`。
3. `lock_shared` 阻塞直到拿到共享锁。
4. `unlock` 释放当前句柄持有的锁。
5. 多个句柄可以同时持有共享锁；共享锁存在时排他锁必须失败。
6. 必须使用标准库 `File` 锁 API；不得使用 `unsafe` 或外部 crate。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。


## 第 2 部分（gotcha/archive/03-006-stable-partition-no-alloc）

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

