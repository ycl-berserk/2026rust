# 读写锁写锁原子降级（RwLockWriteGuard::downgrade）

在 Rust 1.92 中用纯标准库实现以下函数（不得使用 `unsafe`）：

```rust
use std::sync::{RwLockReadGuard, RwLockWriteGuard};

pub fn update_and_downgrade<'a, T, F>(
    mut guard: RwLockWriteGuard<'a, T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T);
```

## 要求

1. 先调用 `update(&mut *guard)` 修改受保护的数据。
2. 随后将 `guard` **原子降级**为 `RwLockReadGuard<'a, T>` 并返回：降级过程中**绝不能**释放锁再重新加读锁（即等待中的其它写者绝不能趁机抢占锁并修改数据，也不能存在无锁空窗期）。
3. `T` 无任何 trait 约束（不得要求 `Clone`、`Copy`、`Default` 或 `Debug`）。

只输出 `lib.rs`，只使用标准库，不得使用 `unsafe`。
