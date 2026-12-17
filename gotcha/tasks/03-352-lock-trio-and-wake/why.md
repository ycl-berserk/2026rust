# 03-352：三种锁状态查询 + 可计数 Waker

## 考点

1. `File::try_lock*`（1.89）返回 `Result<(), TryLockError>`；
2. `std::task::Wake` 的 `wake_by_ref` 签名必须是 `self: &Arc<Self>`，
   且 `Waker::from(Arc<W>)` 构造。

## 基线实测（128k / 20min）

3 次 **2/3 翻车**：

- `run1` `PASS`。
- `run2`、`run3` `COMPILE_ERROR`：`error[E0308]: ? operator has incompatible types`
  （锁函数把 `try_lock()?` 的 `()` 当 `bool`）。

## 正解

锁函数用 `match file.try_lock()` 分别处理 `Ok(())`（解锁后返回）、
`WouldBlock`、`Error(e)`；`WakeCounter` 实现 `Wake` 的 `wake` /
`wake_by_ref(self: &Arc<Self>)`。

## 隐藏测试怎么抓

双句柄验证三种锁状态；`wake_by_ref` + `clone` + `wake` 后计数必须为 3。
