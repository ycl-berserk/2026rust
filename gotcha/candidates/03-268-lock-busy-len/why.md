# 03-268：忙闲状态与文件长度

## 考点

`File::try_lock()`（Rust 1.89）返回 `Result<(), TryLockError>`；
本题把它包成 `(bool, u64)`：空闲返回 `(false, 文件长度)`，忙返回 `(true, 0)`。

## 基线实测（`mimo-v2.6-pro`，`temperature=1`，`thinking=enabled`，16k）

3 次有效样本 **2/3 翻车**：

- `t1` `COMPILE_ERROR`：写成 `if !file.try_lock() { ... }`，把 `Result` 当 `bool`。
- `t2` `PASS`。
- `t3` `COMPILE_ERROR`：同类型错。

## 正解

```rust
match file.try_lock() {
    Ok(()) => { file.unlock()?; Ok((false, file.metadata()?.len())) }
    Err(TryLockError::WouldBlock) => Ok((true, 0)),
    Err(TryLockError::Error(e)) => Err(e),
}
```

## 隐藏测试怎么抓

`tests/hidden.rs` 用两个句柄验证：空闲时 `(false, 5)`，被另一句柄持锁时 `(true, 0)`，
解锁后恢复；`u64` 语义在题面里写死，避免“题面没写、测试硬测”。
