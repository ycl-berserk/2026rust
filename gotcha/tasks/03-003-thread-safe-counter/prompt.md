# 题目：线程安全计数器

实现一个可以被多个线程共享的计数器：

```rust
pub struct Counter {
    // 字段自定
}

impl Counter {
    pub fn new() -> Counter;
    pub fn incr(&self);
    pub fn get(&self) -> u64;
}
```

要求：

1. `Counter` 必须满足 `Send + Sync + 'static`，可以被 `std::sync::Arc<Counter>` 共享给多个线程。
2. `new()` 返回计数为 0 的计数器。
3. `incr(&self)` 把计数加 1；可以从任意多个线程同时调用，**不能丢计数**：N 个线程各调用 M 次后，`get()` 必须正好等于 `N * M`。
4. `get(&self)` 返回当前计数。
5. 只能使用标准库；不得使用 `unsafe`；正常路径不得 panic。
6. 不要求 `Clone`、`Default`、`Debug`。只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
