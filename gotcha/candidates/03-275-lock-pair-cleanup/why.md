# 03-275：同时锁两个文件并在失败时清理

## 考点

`TryLockError` + **锁清理**：第二个文件忙时必须解锁第一个，不能泄漏锁。

## 基线实测（16k）

3 次 **2/3 翻车**：

- `x1` `COMPILE_ERROR`：`if !a.try_lock()?`，并把 `match b.try_lock()` 写成
  `Ok(true) / Ok(false)`。
- `x2` `COMPILE_ERROR`：同类型错。
- `x3` `PASS`。

## 正解

```rust
match a.try_lock() { Ok(()) => {}, Err(WouldBlock) => return Ok(false), Err(Error(e)) => return Err(e) }
match b.try_lock() {
    Ok(()) => { a.unlock()?; b.unlock()?; Ok(true) }
    Err(WouldBlock) => { a.unlock()?; Ok(false) }
    Err(Error(e)) => { let _ = a.unlock(); Err(e) }
}
```

## 隐藏测试怎么抓

`second_busy_does_not_leak_first_lock` 在失败后立刻对 `a` 再 `try_lock()`，
只有正确释放才能通过；`first_busy` 验证忙时不去碰 `b`。
