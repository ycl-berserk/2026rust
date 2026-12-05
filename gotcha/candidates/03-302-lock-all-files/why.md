# 03-302：一次锁住多个文件并在失败时全部释放

## 考点

`TryLockError` + 循环里的锁清理：任意一个忙或出错时，已经拿到的锁必须全部释放。

## 基线实测（16k）

2 次有效样本 **2/2 翻车**（另 1 次被 5 分钟上限误杀）：

- `d1` `COMPILE_ERROR`：`match file.try_lock()` 写成 `Ok(true) / Ok(false)`。
- `d3` `COMPILE_ERROR`：同类型错。

## 正解

```rust
for file in files {
    match file.try_lock() {
        Ok(()) => acquired.push(file),
        Err(TryLockError::WouldBlock) => { for h in acquired { h.unlock()?; } return Ok(false) }
        Err(TryLockError::Error(e)) => { for h in acquired { let _ = h.unlock(); } return Err(e) }
    }
}
for h in acquired { h.unlock()?; }
Ok(true)
```

## 隐藏测试怎么抓

`middle_busy_releases_previous` 在第二个文件被锁后调用，
随后立刻对第一个、第三个文件 `try_lock()`；只有全部释放才能通过。
空切片也必须返回 `Ok(true)`。
