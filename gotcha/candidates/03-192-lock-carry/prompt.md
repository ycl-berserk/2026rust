# 组合题：排他锁 + 进位/借位运算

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

## 第 2 部分：进位/借位/乘法

```rust
pub const fn add_with_carry(a: u32, b: u32, carry: bool) -> (u32, bool);
pub const fn sub_with_borrow(a: u32, b: u32, borrow: bool) -> (u32, bool);
pub const fn mul_with_carry(a: u32, b: u32, carry: u32) -> (u32, u32);
```

1. `add` 计算 `a + b + carry`，返回低 32 位和进位。
2. `sub` 计算 `a - b - borrow`，返回低 32 位和借位。
3. `mul` 计算 `a * b + carry`，返回低 32 位和高 32 位。
4. 三个都是 `const fn`（注：标准库对应方法当前不是 const，用普通 `fn` 也可以）。

## 通用要求

只能使用标准库（Rust 1.91）；不得使用 `unsafe`；
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
