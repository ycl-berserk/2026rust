# 03-346：三种锁状态查询 + 双向倒计时迭代器

## 考点

1. `File::try_lock*`（1.89）返回 `Result<(), TryLockError>`；
2. `Iterator` + `DoubleEndedIterator` + `ExactSizeIterator` + `FusedIterator`
   四个 trait 必须同时实现。

## 基线实测（128k / 20min）

3 次 **2/3 翻车**：

- `k9`、`k10` `COMPILE_ERROR`：`error[E0308]: mismatched types`
  （锁函数把 `try_lock()?` 的 `()` 当 `bool` / 长度）。
- `k11` `PASS`。

## 正解

```rust
match file.try_lock() {
    Ok(()) => { file.unlock()?; Ok(true) }
    Err(TryLockError::WouldBlock) => Ok(false),
    Err(TryLockError::Error(e)) => Err(e),
}
// Countdown 同时实现 Iterator / DoubleEndedIterator / ExactSizeIterator / FusedIterator
```

## 隐藏测试怎么抓

双句柄验证三种锁状态；迭代器验证正向 `[3,2,1,0]`、反向 `[0,1,2,3]`、
`len` 与耗尽后一直 `None`。
