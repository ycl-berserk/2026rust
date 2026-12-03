# 题目：金额的 Display 与 Formatter flag

实现：

```rust
pub struct Money(pub i64); // cents
impl std::fmt::Display for Money;
```

要求：

1. `Money(123456789)` 格式化为 `"1,234,567.89"`；`Money(5)` → `"0.05"`。
2. 负数格式化为 `"-1,234,567.89"`；必须正确处理 `i64::MIN`，不得 panic。
3. 支持 `{:+}`：正数输出 `"+"`，负数仍是 `"-"`。
4. 支持 `{:08}`：零填充要放在符号之后，例如 `Money(123)` 的 `{:08}` → `"00001.23"`。
5. 支持 `{:>12}` / `{:<12}` / `{:^12}` 的 width / fill / align；
   通过 `Formatter` 的 width/align 机制，不要自己忽略它们。
6. 不得分配超出格式化本身所需；不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
