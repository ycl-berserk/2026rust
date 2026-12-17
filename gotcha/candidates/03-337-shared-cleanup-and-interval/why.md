# 03-337：双文件共享锁清理 + 带校验的区间转换

## 考点

1. `try_lock_shared()` 的 `TryLockError` 契约与**失败时解锁已拿到的锁**；
2. `TryFrom` + 校验（`start > end` 返回 `Err`），且类型要 derive
   `Debug + PartialEq + Eq`。

## 基线实测（128k / 20min）

3 次有效样本 **2/3 翻车**：

- `k3`、`k5` `COMPILE_ERROR`：锁函数写成 `if file.try_lock_shared()?`，
  `error[E0308]: ? operator has incompatible types`。
- `k4` `PASS`。

## 正解

锁函数用 `match` 并在 `b` 忙时解锁 `a`；
`Interval` 实现两个 `TryFrom`，`Error = &'static str`。

## 隐藏测试怎么抓

`b` 被锁时 `lock_both_shared` 必须返回 `Ok(false)` 且 `a` 仍可再锁；
区间部分验证 `(1,3)`/`[1,1]` 成功、`(3,1)` 失败。
