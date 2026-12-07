# 03-338：双文件共享锁清理 + 双向倒计时迭代器

## 考点

1. `try_lock_shared()` 的 `TryLockError` 契约与失败清理；
2. `Iterator` + `DoubleEndedIterator` + `ExactSizeIterator` + `FusedIterator`
   四个 trait 必须同时实现。

## 基线实测（128k / 20min）

3 次有效样本 **2/3 翻车**：

- `k3`、`k4` `COMPILE_ERROR`：锁函数写成 `if file.try_lock_shared()?`，
  `error[E0308]: ? operator has incompatible types`。
- `k5` `PASS`。

## 正解

锁函数用 `match` 并在失败时解锁 `a`；
`Countdown` 用 `front/back/remaining` 同时支持正向、反向、`len` 与融合迭代。

## 隐藏测试怎么抓

`b` 被锁时 `lock_both_shared` 返回 `Ok(false)` 且 `a` 可再锁；
迭代器验证正向 `[3,2,1,0]`、反向 `[0,1,2,3]`、`len` 与耗尽后一直 `None`。
