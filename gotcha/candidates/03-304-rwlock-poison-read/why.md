# 03-304：中毒读写锁的恢复与降级

## 考点

- 读锁中毒恢复（`read()` 的 `PoisonError`）；
- 写锁恢复 + `RwLockWriteGuard::downgrade`（1.92，关联函数）。

## 基线实测（16k）

3 次 **3/3 翻车**，全部 `COMPILE_ERROR`：

- 恢复部分写对，但降级写成 `guard.downgrade()`，
  报 `E0599: no method named downgrade`。

## 正解

```rust
pub fn recover_read<'a, T>(lock: &'a RwLock<T>) -> RwLockReadGuard<'a, T> {
    match lock.read() { Ok(g) => g, Err(p) => p.into_inner() }
}

pub fn recover_write_and_downgrade<'a, T, F>(lock: &'a RwLock<T>, update: F) -> RwLockReadGuard<'a, T>
where F: FnOnce(&mut T) {
    let mut guard = match lock.write() { Ok(g) => g, Err(p) => p.into_inner() };
    update(&mut *guard);
    RwLockWriteGuard::downgrade(guard)
}
```

## 隐藏测试怎么抓

先制造中毒写锁，再验证 `recover_read` 不 panic、
`recover_write_and_downgrade` 能修改数据并降级，且降级期间写者进不来。
