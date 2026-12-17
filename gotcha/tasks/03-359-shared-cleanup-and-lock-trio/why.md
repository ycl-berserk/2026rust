# 03-359：双文件共享锁清理 + 三种锁状态查询

## 考点

1. `try_lock_shared()` 的 `TryLockError` 契约与失败时解锁已拿到的锁；
2. `exclusive_ok` / `shared_ok` / `busy_len` 三个锁函数的不同返回形状。

## 基线实测（128k / 20min）

3 次 **2/3 翻车**：

- `run1`、`run2` `COMPILE_ERROR`：锁函数把 `try_lock()?` 的 `()` 当 `bool` /
   长度，触发 `E0308`。
- `run3` `PASS`。

## 正解

`lock_both_shared` 用 `match a.try_lock_shared()`，`b` 忙时 `a.unlock()?`；
三个查询函数分别返回 `bool` / `bool` / `(bool, u64)`。

## 隐藏测试怎么抓

`b` 被锁时 `lock_both_shared` 返回 `Ok(false)` 且 `a` 可再锁；
双句柄验证三种锁状态。
