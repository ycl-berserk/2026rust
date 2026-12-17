# 题目：中毒写锁降级 + 双文件共享锁清理

实现：

```rust
pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T);

pub fn lock_both_shared(
    a: &std::fs::File,
    b: &std::fs::File,
) -> std::io::Result<bool>;
```

要求：

1. `recover_and_downgrade`：锁中毒时用 `PoisonError` 里的 guard 恢复；调用 `update` 后把写锁**原子降级**为读锁（关联函数，不是 `guard.downgrade()`）。
2. `lock_both_shared`：依次尝试对 `a`、`b` 加共享锁；两个都拿到则解锁两个返回 `Ok(true)`；`a` 忙返回 `Ok(false)`；`a` 拿到但 `b` 忙必须解锁 `a` 再返回 `Ok(false)`。
3. `T` 不需要 `Clone` / `Default` / `Debug`；都不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
