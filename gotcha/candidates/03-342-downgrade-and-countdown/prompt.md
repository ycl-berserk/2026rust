# 题目：中毒写锁降级 + 双向倒计时迭代器

实现：

```rust
pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T);

pub struct Countdown;

impl Countdown {
    pub fn new(start: u32) -> Countdown;
}
```

要求：

1. `recover_and_downgrade`：中毒时用 `PoisonError` 恢复；`update` 后把写锁**原子降级**为读锁（关联函数，不是 `guard.downgrade()`）。
2. `Countdown` 必须同时实现 `Iterator<Item = u32>`（产出 `start, start-1, ..., 0`）、
   `DoubleEndedIterator`（`next_back` 从 `0` 反向）、`ExactSizeIterator`、`FusedIterator`。
3. `T` 不需要 `Clone` / `Default` / `Debug`；不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
