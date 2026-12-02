# 组合题：排他锁 + 无符号减有符号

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

## 第 2 部分：无符号减有符号

```rust
pub const fn checked_sub_u64(a: u64, b: i64) -> Option<u64>;
pub const fn checked_signed_diff_u64(a: u64, b: u64) -> Option<i64>;
```

1. 与 1.90/1.91 标准库的 `checked_sub_signed` / `checked_signed_diff` 一致。
2. 两个都是 `const fn`；溢出返回 `None`，不得 panic。

## 通用要求

只能使用标准库（Rust 1.91）；不得使用 `unsafe`；
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
