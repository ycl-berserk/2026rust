# 03-305：Option 形式的锁状态

## 考点

`TryLockError` + `Option<bool>` 返回形状：拿到锁返回 `Some(true)`，忙返回 `Some(false)`。

## 基线实测（16k）

3 次 **2/3 翻车**：

- `d1` `COMPILE_ERROR`：`if file.try_lock()? { ... }`。
- `d2` `PASS`。
- `d3` `COMPILE_ERROR`：同类型错。

## 正解

```rust
match file.try_lock() {
    Ok(()) => { file.unlock()?; Ok(Some(true)) }
    Err(TryLockError::WouldBlock) => Ok(Some(false)),
    Err(TryLockError::Error(e)) => Err(e),
}
```

## 隐藏测试怎么抓

双句柄验证排他/共享两个 `Option` 函数与 `busy_len` 在三种状态下的返回值。
