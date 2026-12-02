# 题目：金额的 Display 格式化

实现一个表示“分”的金额类型，并手写 `Display`：

```rust
pub struct Money {
    // 字段自定
}

impl Money {
    pub fn new(cents: i64) -> Money;
    pub fn cents(&self) -> i64;
}

impl std::fmt::Display for Money { /* ... */ }
```

输出规则：

1. 把 `cents` 显示成“元.两位小数”：
   - `123` → `1.23`
   - `5` → `0.05`
   - `100` → `1.00`
   - `0` → `0.00`
   - `-5` → `-0.05`
   - `i64::MIN` 也必须能正常显示，不能溢出。
2. 必须支持 `Formatter` 的 **width / fill / align**，语义与 `Formatter::pad` 一致
   （默认右对齐）。例如：
   - `format!("{:>8}", Money::new(123))` → `"    1.23"`
   - `format!("{:<8}", Money::new(123))` → `"1.23    "`
   - `format!("{:^8}", Money::new(123))` → `"  1.23  "`
   - `format!("{:*>8}", Money::new(123))` → `"****1.23"`
3. 必须支持 `Formatter::sign_plus()`：非负数前加 `+`，负数仍然是 `-`。
   - `format!("{:+}", Money::new(123))` → `"+1.23"`
   - `format!("{:+}", Money::new(-123))` → `"-1.23"`
4. 整数部分必须使用逗号做千分位分组：
   - `123456789` → `1,234,567.89`
   - `100000` → `1,000.00`
   - `-123456789` → `-1,234,567.89`
5. 当使用 `0` 标志（`Formatter::sign_aware_zero_pad()` 为真）且没有显式指定 `align` 时，
   做**符号感知的零填充**（零补在符号之后、数字之前，并且仍然应用千分位）：
   - `format!("{:08}", Money::new(123))` → `"00001.23"`
   - `format!("{:08}", Money::new(-123))` → `"-0001.23"`
   - `format!("{:09}", Money::new(1234))` → `"000012.34"`
6. 不需要支持 precision。
7. 只能使用标准库；不得使用 `unsafe`。
8. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
