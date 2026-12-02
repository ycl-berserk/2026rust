# 组合题：多个独立部分

> 每个部分都必须实现；任何一处错误都会让隐藏测试失败。


## 第 1 部分（gotcha/tasks/03-122-lock-shared）

# 题目：共享锁与排他锁

实现：

```rust
pub fn try_lock_shared(file: &std::fs::File) -> Result<bool, std::io::Error>;
pub fn try_lock_exclusive(file: &std::fs::File) -> Result<bool, std::io::Error>;
pub fn lock_shared(file: &std::fs::File) -> Result<(), std::io::Error>;
pub fn unlock(file: &std::fs::File) -> Result<(), std::io::Error>;
```

要求：

1. `try_lock_shared`：拿到共享锁返回 `Ok(true)`；被排他锁挡住返回 `Ok(false)`；其它错误 `Err`。
2. `try_lock_exclusive`：拿到排他锁返回 `Ok(true)`；被任何锁挡住返回 `Ok(false)`；其它错误 `Err`。
3. `lock_shared` 阻塞直到拿到共享锁。
4. `unlock` 释放当前句柄持有的锁。
5. 多个句柄可以同时持有共享锁；共享锁存在时排他锁必须失败。
6. 必须使用标准库 `File` 锁 API；不得使用 `unsafe` 或外部 crate。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。


## 第 2 部分（gotcha/archive/03-004-reentrant-registry）

# 题目：线程安全、可重入的订阅注册表

实现：

```rust
pub struct Registry {
    // 字段自定
}

impl Registry {
    pub fn new() -> Registry;
    pub fn subscribe(&self, priority: i32, callback: impl Fn(u32) + Send + Sync + 'static) -> usize;
    pub fn unsubscribe(&self, id: usize);
    pub fn emit(&self, value: u32);
}
```

要求：

1. `Registry` 必须满足 `Send + Sync + 'static`，可以被 `std::sync::Arc<Registry>` 共享给多个线程。
2. `subscribe` 返回一个唯一 id（从 0 开始递增）；`unsubscribe` 未知 id 是空操作。
3. `emit` 按 `priority` **从大到小**调用订阅者；`priority` 相同时按订阅顺序（id 从小到大）。
4. 每次 `emit` 的订阅者集合在 `emit` 开始时确定：
   - 回调中新增的订阅者不参与本次 `emit`；
   - 回调中取消的订阅者仍然参与本次 `emit`（集合已确定），下一次不再参与。
5. 回调里可以继续调用 `subscribe` / `unsubscribe` / `emit`（包括递归 `emit`），
   **不得 panic、不得死锁**。
6. 多个线程可以同时调用 `emit`，每个 `emit` 都要完整调用自己的快照，不能丢回调、不能数据竞争。
7. 只能使用标准库；不得使用 `unsafe`；不得在正常路径 panic（包括锁中毒后也要继续工作）。
8. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。

