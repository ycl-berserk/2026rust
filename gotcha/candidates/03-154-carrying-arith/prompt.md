# 题目：带进位的整数运算

实现：

```rust
pub const fn add_with_carry(a: u32, b: u32, carry: bool) -> (u32, bool);
pub const fn sub_with_borrow(a: u32, b: u32, borrow: bool) -> (u32, bool);
pub const fn mul_with_carry(a: u32, b: u32, carry: u32) -> (u32, u32);
```

要求：

1. `add_with_carry(a, b, carry)` 计算 `a + b + carry as u32`，
   返回低 32 位和是否产生进位。
2. `sub_with_borrow(a, b, borrow)` 计算 `a - b - borrow as u32`，
   返回低 32 位和是否产生借位。
3. `mul_with_carry(a, b, carry)` 计算 `a * b + carry`，返回低 32 位和高 32 位。
4. 三个函数都是普通函数；不需要 `const`。
5. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名；
   不要写文档注释或示例，保持实现精简。

