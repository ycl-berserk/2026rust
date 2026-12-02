# 题目：const 的 no-op Waker

实现：

```rust
pub const fn noop_waker() -> &'static std::task::Waker;
```

要求：

1. 必须是 **`const fn`**，能在 `const` 上下文里调用，例如：
   ```rust
   const W: &'static std::task::Waker = noop_waker();
   ```
2. 返回的 `Waker` 被 `wake()` / `wake_by_ref()` 唤醒时必须是空操作，不得 panic。
3. `Waker::clone` 之后仍然可用；`wake` / `wake_by_ref` 不得 panic。
4. 不得使用 `unsafe`；不得引入外部 crate。
5. 只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。

