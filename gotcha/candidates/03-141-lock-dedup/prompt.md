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


## 第 2 部分（gotcha/archive/03-009-dedup-no-alloc）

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

