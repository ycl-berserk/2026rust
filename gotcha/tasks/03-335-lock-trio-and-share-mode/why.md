# 03-335：三种锁状态查询 + Windows 独占共享模式

## 考点

1. `File::try_lock*`（1.89）返回 `Result<(), TryLockError>`；
2. `std::os::windows::fs::OpenOptionsExt::share_mode(0)` 独占共享模式。

## 基线实测（128k / 20min）

3 次 **3/3 翻车**，全部 `COMPILE_ERROR`：

- 三个锁函数都写成 `if file.try_lock()?` / `let acquired = file.try_lock()?`，
  报 `error[E0308]: ? operator has incompatible types`。

## 正解

锁函数用 `match file.try_lock()` 分别处理 `Ok(())`（解锁后返回）、
`WouldBlock`、`Error(e)`；`open_exclusive` 用 `share_mode(0)`。

## 隐藏测试怎么抓

双句柄验证三种锁状态；`open_exclusive` 存活期间普通打开必须失败，drop 后恢复。
