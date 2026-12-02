# 组合题：排他锁 + 字符边界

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

## 第 2 部分：UTF-8 字符边界

```rust
pub const fn floor_boundary(s: &str, index: usize) -> usize;
pub const fn ceil_boundary(s: &str, index: usize) -> usize;
pub fn safe_prefix(s: &str, max_bytes: usize) -> &str;
```

1. `floor_boundary` / `ceil_boundary` 返回不超过 / 不小于 `index` 的最近 UTF-8 字符边界；
   `index >= s.len()` 时返回 `s.len()`。
2. 前两个是 `const fn`。
3. `safe_prefix` 返回 `&s[..floor_boundary(s, max_bytes)]`，不得 panic。

## 通用要求

只能使用标准库（Rust 1.91）；不得使用 `unsafe`；
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
