# 题目：const 的小时/分钟 Duration

实现：

```rust
pub const fn hours(n: u64) -> std::time::Duration;
pub const fn mins(n: u64) -> std::time::Duration;
```

要求：

1. `hours(n)` 等于 `n` 小时；`mins(n)` 等于 `n` 分钟。
2. 两个函数都必须是 `const fn`，能在 `const` 上下文调用。
3. 数值超出 `Duration` 能表示的范围时，必须 panic（和标准库一致），不得静默回绕。
4. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
