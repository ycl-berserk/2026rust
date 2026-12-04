# 03-279：中毒写锁恢复并原子降级

## 考点

- `RwLock` 中毒后用 `PoisonError::into_inner()` 恢复；
- `RwLockWriteGuard::downgrade`（Rust 1.92）是**关联函数**，不是方法。

## 基线实测（16k / 32k）

2 次有效样本 **2/2 翻车**，都是 `COMPILE_ERROR`：

- `x1`：恢复部分写对了，但降级写成 `guard.downgrade()`，报
  `E0599: no method named downgrade`。
- `y1`：同样的方法/关联函数错。

（另有 2 次被 4 分钟上限误杀，未计入。）

## 正解

```rust
let mut guard = match lock.write() { Ok(g) => g, Err(p) => p.into_inner() };
update(&mut *guard);
RwLockWriteGuard::downgrade(guard)
```

## 隐藏测试怎么抓

先用 `catch_unwind` 制造中毒写锁，再调用本函数；
若用 `unwrap()` 会 panic，若用方法形式会编译失败，
通过后还要验证降级期间写者进不来。
