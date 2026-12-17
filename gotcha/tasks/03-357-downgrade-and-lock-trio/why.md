# 03-357：中毒写锁降级 + 三种锁状态查询

## 考点

双触发点：`RwLockWriteGuard::downgrade`（关联函数）+ `PoisonError` 恢复，
以及 `File::try_lock*` 的 `TryLockError` 契约。

## 基线实测（128k / 20min）

有效样本 **2/3 翻车**：

- `run3` `COMPILE_ERROR`、`u1217k` `COMPILE_ERROR`：
  `error[E0308]: mismatched types`。
- `u1217j` `PASS`。
- 另有 2 次网关 500（`API_ERROR`），不计入。

## 正解

```rust
let mut guard = match lock.write() { Ok(g) => g, Err(p) => p.into_inner() };
update(&mut *guard);
RwLockWriteGuard::downgrade(guard)
```

锁函数用 `match file.try_lock()` 处理 `Ok(())` / `WouldBlock` / `Error(e)`。

## 隐藏测试怎么抓

先制造中毒写锁再降级；双句柄验证排他/共享/忙长度三函数。
