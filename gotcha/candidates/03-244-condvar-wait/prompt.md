# 题目：等待标志位

实现：

```rust
pub fn wait_until(
    flag: &std::sync::Mutex<bool>,
    cv: &std::sync::Condvar,
) -> bool;
```

要求：

1. 一直等到 `*flag == true` 才返回 `true`。
2. 等待期间可能收到与 flag 变化无关的通知；收到这种通知后必须继续等待，不能提前返回。
3. 不得死锁；不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
