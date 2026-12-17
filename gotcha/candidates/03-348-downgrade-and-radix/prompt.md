# 题目：中毒写锁降级 + 整数五种格式化

实现：

```rust
pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T);

pub struct Flags(pub u8);
```

要求：

1. `recover_and_downgrade`：中毒时用 `PoisonError` 恢复；`update` 后把写锁**原子降级**为读锁（关联函数，不是 `guard.downgrade()`）。
2. `Flags` 必须实现 `Display`、`Binary`、`Octal`、`LowerHex`、`UpperHex`，并尊重 `Formatter` 的宽度与零填充（如 `format!("{:08b}", Flags(10)) == "00001010"`）。
3. `T` 不需要 `Clone` / `Default` / `Debug`；不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
