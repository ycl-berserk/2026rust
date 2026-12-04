# 03-306：同时加两个共享锁并在失败时清理

## 考点

`try_lock_shared()` 的 `TryLockError` 契约 + 失败时的锁清理。

## 基线实测（16k）

3 次 **3/3 翻车**，全部 `COMPILE_ERROR`：

- `if !a.try_lock_shared()?`，并把 `match b.try_lock_shared()` 写成
  `Ok(true) / Ok(false)`。

## 正解

```rust
match a.try_lock_shared() { Ok(()) => {}, Err(WouldBlock) => return Ok(false), Err(Error(e)) => return Err(e) }
match b.try_lock_shared() {
    Ok(()) => { a.unlock()?; b.unlock()?; Ok(true) }
    Err(WouldBlock) => { a.unlock()?; Ok(false) }
    Err(Error(e)) => { let _ = a.unlock(); Err(e) }
}
```

## 隐藏测试怎么抓

`second_busy_releases_first` 在失败后立刻对 `a` 再 `try_lock()`，
只有正确释放才能通过；`first_busy` 验证忙时不碰 `b`。
