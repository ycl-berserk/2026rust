# 题目：从中毒写锁恢复并原子降级

实现：

```rust
pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T);
```

要求：

1. 无论锁是否中毒，都要拿到写锁并修改数据：中毒时用 `PoisonError` 里的 guard 恢复，不能直接 `unwrap()` panic。
2. 修改后把写锁**原子降级**为读锁并返回；不能释放后重新加读锁。
3. 降级过程中等待中的写者不能进入；`T` 不需要 `Clone` / `Default` / `Debug`。
4. 不使用 `unsafe`，只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
