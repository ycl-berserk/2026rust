# 题目：中毒写锁降级 + Sum / Product / FromIterator

实现：

```rust
pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T);

pub struct Acc(pub i64);
```

要求：

1. `recover_and_downgrade`：中毒时用 `PoisonError` 恢复；`update` 后把写锁**原子降级**为读锁（关联函数，不是 `guard.downgrade()`）。
2. `Acc` 必须实现 `Add` / `Mul`（四种所有权组合）、`AddAssign` / `MulAssign`（owned 与 `&Acc`）、
   `Sum`（owned 与 `&Acc`，空迭代器得 `Acc(0)`）、`Product`（空迭代器得 `Acc(1)`）、
   `FromIterator<i64>` 与 `FromIterator<&i64>`（`collect` 等于求和）。
3. `T` 不需要 `Clone` / `Default` / `Debug`；不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
