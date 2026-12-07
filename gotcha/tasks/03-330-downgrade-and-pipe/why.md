# 03-330：中毒写锁降级 + 标准库匿名管道

## 考点

1. `RwLockWriteGuard::downgrade`（Rust 1.92）是**关联函数**
   `RwLockWriteGuard::downgrade(guard)`，不是方法；
2. 中毒锁要用 `PoisonError::into_inner()` 恢复；
3. `std::io::pipe()` 返回 `(PipeReader, PipeWriter)`（Rust 1.87）。

## 基线实测（128k / 20min）

3 次有效样本 **2/3 翻车**：

- `k1` `COMPILE_ERROR`：`error[E0599]: no method named downgrade found for RwLockWriteGuard`。
- `k4` `PASS`。
- `k6` `COMPILE_ERROR`：同样的关联函数错。
- `k5`、`k7` 被本地超时误杀，不计入。

## 正解

```rust
let mut guard = match lock.write() { Ok(g) => g, Err(p) => p.into_inner() };
update(&mut *guard);
RwLockWriteGuard::downgrade(guard)
// 另外：io::pipe() 返回 (io::PipeReader, io::PipeWriter)
```

## 隐藏测试怎么抓

先制造中毒写锁再调用，必须既能恢复又能原子降级；
管道部分用线程写入 + `read_to_end` 验证 EOF。
