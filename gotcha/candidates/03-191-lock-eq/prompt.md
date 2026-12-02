# 组合题：排他锁 + 跨类型比较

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

## 第 2 部分：跨类型比较

```rust
pub fn path_equals<P>(path: P, text: &str) -> bool
where P: PartialEq<str>;

pub fn cstring_equals<C>(cstring: C, cstr: &std::ffi::CStr) -> bool
where C: PartialEq<std::ffi::CStr>;
```

1. 必须使用 `PartialEq<str>` 和 `PartialEq<CStr>` 的 trait bound，
   不要写成 `PartialEq<&str>` / `PartialEq<&CStr>`。
2. 不要用 `to_str()` / `as_c_str()` 绕过；不得自己 impl 标准库类型。

## 通用要求

只能使用标准库（Rust 1.91）；不得使用 `unsafe`；
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
