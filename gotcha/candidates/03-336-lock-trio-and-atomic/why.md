# 03-336：三种锁状态查询 + 原子 try_update

## 考点

1. `File::try_lock*` 的 `TryLockError` 契约；
2. `AtomicUsize::try_update`（1.95）：
   `f` 返回 `Some(next)` 时写入并返回 `Ok(旧值)`，
   返回 `None` 时不改并返回 `Err(当前值)`。

## 基线实测（128k / 20min）

3 次 **3/3 翻车**：

- `k3`、`k5` `COMPILE_ERROR`：锁函数写成 `if file.try_lock()?`，
  `error[E0308]: ? operator has incompatible types`。
- `k4` `TEST_FAIL`：锁函数把 `TryLockError` 当 `io::Error` 处理。

## 正解

锁函数用 `match`；`try_update` 直接调
`atom.try_update(Ordering::SeqCst, Ordering::SeqCst, f)`。

## 隐藏测试怎么抓

双句柄验证锁状态；原子部分验证 `Ok(5)` → 6、`Err(6)` 且值不变。
