# 题目：中毒读写锁的恢复与降级

实现：

```rust
pub fn recover_read<'a, T>(lock: &'a std::sync::RwLock<T>) -> std::sync::RwLockReadGuard<'a, T>;
pub fn recover_write_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T);
```

要求：

1. 无论锁是否中毒都必须拿到 guard：中毒时用 `PoisonError` 里的 guard，不能 `unwrap()` panic。
2. `recover_write_and_downgrade`：拿到写锁后调用 `update`，再把写锁**原子降级**为读锁（不能释放后重新加读锁）。
3. `T` 不需要 `Clone` / `Default` / `Debug`；不得使用 `unsafe`。
4. 只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
