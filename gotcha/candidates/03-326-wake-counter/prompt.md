# 题目：可计数的 Waker

实现：

```rust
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

1. `WakeCounter` 通过 `std::task::Wake` 实现唤醒计数。
2. `make_waker` 返回由该 `Arc<WakeCounter>` 构造的 `Waker`。
3. 每次 `wake()` / `wake_by_ref()` 都必须把 `count` 加 1；
   `Waker` 被 clone 后唤醒仍然计到同一个 `count`。
4. 不使用 `unsafe`，只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
