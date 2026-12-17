# 题目：双文件共享锁清理 + 可计数 Waker

实现：

```rust
pub fn lock_both_shared(
    a: &std::fs::File,
    b: &std::fs::File,
) -> std::io::Result<bool>;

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

1. `lock_both_shared`：依次尝试对 `a`、`b` 加共享锁；两个都拿到则解锁两个返回 `Ok(true)`；`a` 忙返回 `Ok(false)`；`a` 拿到但 `b` 忙必须解锁 `a` 再返回 `Ok(false)`。
2. `WakeCounter` 通过 `std::task::Wake` 计数；`make_waker` 返回由该 `Arc` 构造的 `Waker`；每次 `wake` / `wake_by_ref` 都 `count += 1`。
3. 都不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
