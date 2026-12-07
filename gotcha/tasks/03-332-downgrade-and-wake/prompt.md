# 题目：中毒写锁降级 + 可计数 Waker

实现：

```rust
pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T);

use std::sync::atomic::AtomicUsize;
use std::task::Waker;

pub struct WakeCounter {
    pub count: AtomicUsize,
}

impl WakeCounter {
    pub fn new() -> WakeCounter;
}

pub fn make_waker(counter: std::sync::Arc<WakeCounter>) -> Waker;
```

要求：

1. `recover_and_downgrade`：中毒恢复 + **原子降级**（关联函数）。
2. `WakeCounter` 通过 `std::task::Wake` 计数；`make_waker` 返回由该 `Arc` 构造的 `Waker`；每次 `wake` / `wake_by_ref` 都 `count += 1`。
3. 不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
