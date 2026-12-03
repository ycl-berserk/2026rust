# 题目：可手动 poll 的倒计时 Future

实现：

```rust
pub struct Countdown {
    // 字段自定
}

impl Countdown {
    pub fn new(remaining: u8) -> Self;
}

impl std::future::Future for Countdown {
    type Output = u8;
}
```

要求：

1. 初始 `remaining = n`；每次 `poll`：
   - 如果还没到 0：把 `remaining` 减一，唤醒一次 waker，返回 `Poll::Pending`；
   - 如果已经到 0：返回 `Poll::Ready(0)`。
2. `remaining == 0` 时第一次 `poll` 直接 `Ready(0)`，不唤醒。
3. 一旦返回过 `Ready`，后续 `poll` 仍然返回 `Ready(0)`，且不再唤醒。
4. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
