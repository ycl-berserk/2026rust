# 题目：中毒写锁降级 + Windows 独占共享模式

仅在 Windows 上实现：

```rust
pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T);

pub fn open_exclusive(path: &std::path::Path) -> std::io::Result<std::fs::File>;
```

要求：

1. `recover_and_downgrade`：锁中毒时用 `PoisonError` 里的 guard 恢复（不能 `unwrap()` panic）；调用 `update` 后把写锁**原子降级**为读锁（关联函数，不是 `guard.downgrade()`）。
2. `open_exclusive`：返回的句柄存活期间，其它句柄用普通 `File::open` 或 `OpenOptions::new().write(true).open` 打开同一文件都必须失败；drop 后恢复正常。
3. `T` 不需要 `Clone` / `Default` / `Debug`；不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
