# 03-354：双文件共享锁清理 + 标准库匿名管道

## 考点

1. `try_lock_shared()` 的 `TryLockError` 契约与失败时解锁已拿到的锁；
2. `std::io::pipe()` 返回 `(PipeReader, PipeWriter)`。

## 基线实测（128k / 20min）

3 次中 2 个有效样本，**2/2 翻车**：

- `run1`、`run3` `COMPILE_ERROR`：`error[E0308]: ? operator has incompatible types`
  （`if !a.try_lock_shared()?`）。
- `run2` 网关 HTTP 500（`API_ERROR`），不计入。

## 正解

```rust
match a.try_lock_shared() {
    Ok(()) => {}
    Err(TryLockError::WouldBlock) => return Ok(false),
    Err(TryLockError::Error(e)) => return Err(e),
}
// b 忙时 a.unlock()?;
// io::pipe()
```

## 隐藏测试怎么抓

`b` 被锁时 `lock_both_shared` 返回 `Ok(false)` 且 `a` 可再锁；
管道用线程写入 + `read_to_end` 验证 EOF。
