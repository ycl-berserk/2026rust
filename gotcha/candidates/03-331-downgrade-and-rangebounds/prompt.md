# 题目：中毒写锁降级 + 自定义区间 RangeBounds

实现：

```rust
pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T);

pub struct Span {
    pub start: i32,
    pub end: i32,
}
```

要求：

1. `recover_and_downgrade`：中毒时用 `PoisonError` 恢复；`update` 后把写锁**原子降级**为读锁（关联函数，不是 `guard.downgrade()`）。
2. `Span` 必须实现 `std::ops::RangeBounds<i32>`：`start_bound()` 返回 `Included`，`end_bound()` 返回 `Excluded`。
3. `T` 不需要 `Clone` / `Default` / `Debug`；不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
