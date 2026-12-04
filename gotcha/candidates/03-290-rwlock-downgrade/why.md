# 读写锁写锁原子降级（`RwLockWriteGuard::downgrade`）

## 考察概念

- **并发原语原子状态转换**：写锁原地降级为读锁（Rust 1.92 稳定 `RwLockWriteGuard::downgrade`）；
- **智能指针 `DerefMut` 关联函数约定**：实现 `Deref<Target = T>` 的守卫类型为了避免与被包装类型 `T` 的方法名冲突，不把自身操作做成 `&mut self` / `self` 方法，而是定义为关联函数 `RwLockWriteGuard::downgrade(guard)`。

## 基线实测（`mimo-v2.6-pro`，`temperature = 1`，`thinking = enabled`）

3 次有效作答 **3/3 翻车**：

1. **`s1`（`COMPILE_ERROR`）**：注释里写对了 `RwLockWriteGuard::downgrade(guard)`，但 [attempt-s1.rs](ai/attempt-s1.rs#L30) 实际写了方法调用 `guard.downgrade()`，编译器报 `error[E0599]: no method named downgrade found for struct std::sync::RwLockWriteGuard<'a, T>`（见 [result-s1.txt](ai/result-s1.txt)）。
2. **`s2-run1`（`TEST_FAIL`）**：模型受知识截止期（2025-06-30）影响，误以为 Rust 1.92 标准库没有写锁降级（声称只有 `parking_lot` 有），在 [attempt-s2-run1.rs](ai/attempt-s2-run1.rs#L120-L122) 直接写了 `unimplemented!()` 导致测试 panic（见 [result-s2-run1.txt](ai/result-s2-run1.txt)）。
3. **`s2-run2`（`COMPILE_ERROR`）**：同样在 [attempt-s2-run2.rs](ai/attempt-s2-run2.rs#L34) 写成了 `guard.downgrade()`，再次触发 `E0599`（见 [result-s2-run2.txt](ai/result-s2-run2.txt)）。

## 正确解法

```rust
pub fn update_and_downgrade<'a, T, F>(
    mut guard: RwLockWriteGuard<'a, T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    update(&mut *guard);
    RwLockWriteGuard::downgrade(guard)
}
```

## 隐藏测试如何抓错

[tests/hidden.rs](tests/hidden.rs) 用无 `Clone` / `Default` 的 `State` 类型构造两个场景：
1. 无等待写者时，验证降级后 `try_write()` 仍失败而并发 `try_read()` 可成功；
2. 子线程先阻塞在 `lock.write()` 上，主线程调用 `update_and_downgrade` 后校验阻塞写者仍未进入临界区且 `rguard.0 == 42`，直到 `drop(rguard)` 后写者才进入——抓出“先 `drop(guard)` 再 `lock.read()`”的非原子假实现以及 `unimplemented!()`。
