# 组合题：排他锁 + const Duration

> 两个部分都必须实现。

## 第 1 部分：排他锁 wrapper

```rust
pub fn try_lock_exclusive(file: &std::fs::File) -> std::io::Result<bool>;
pub fn lock_exclusive(file: &std::fs::File) -> std::io::Result<()>;
pub fn unlock(file: &std::fs::File) -> std::io::Result<()>;
```

1. `try_lock_exclusive`：拿到排他锁 `Ok(true)`，被挡住 `Ok(false)`，其它错误 `Err`。
2. `lock_exclusive` 阻塞加锁；`unlock` 解锁。
3. 只能使用标准库；不得使用 `unsafe`。

## 第 2 部分：const 的 Duration

```rust
pub const fn hours(n: u64) -> std::time::Duration;
pub const fn mins(n: u64) -> std::time::Duration;
```

1. 分别是 `n` 小时 / `n` 分钟，必须是 `const fn`。
2. 超出 `Duration` 范围时必须 panic，不得静默回绕。

## 通用要求

只能使用标准库（Rust 1.91）；不得使用 `unsafe`；
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
