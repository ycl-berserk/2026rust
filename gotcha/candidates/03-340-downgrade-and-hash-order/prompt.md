# 题目：中毒写锁降级 + 自定义 Hash 顺序

实现：

```rust
pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T);

pub struct Pair {
    pub first: i32,
    pub second: i32,
}
```

要求：

1. `recover_and_downgrade`：锁中毒时用 `PoisonError` 里的 guard 恢复（不能 `unwrap()` panic）；调用 `update` 后把写锁**原子降级**为读锁（关联函数，不是 `guard.downgrade()`）。
2. `Pair` 必须**手写** `std::hash::Hash`，写入顺序固定为 **先 `second`、后 `first`**，两次都用 `state.write_i32`。
3. `T` 不需要 `Clone` / `Default` / `Debug`；不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
