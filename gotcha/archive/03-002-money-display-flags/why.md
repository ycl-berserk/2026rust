# 03-002：AI 为什么会错

## 题面要求

`Money` 的 `Display` 要支持 width / fill / align / `+` 号、千分位、
符号感知的零填充，并且 `i64::MIN` 不能溢出。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
    let text = format!("{}.{:02}", self.cents / 100, self.cents % 100);
    f.pad(&text)          // ← 忽略 0 标志、千分位，负数取模还会错
}
```

具体会错在：

- `format!("{:08}", Money::new(123))` 得到 `"1.23    "`（补空格，不是 0）；
- `format!("{}", Money::new(123456789))` 得到 `"1234567.89"`（没有千分位）；
- `format!("{}", Money::new(i64::MIN))` 里 `-i64::MIN` 直接溢出 panic；
- 负数 `cents % 100` 得到负数，`{:02}` 输出 `-5` 而不是 `05`。

## 踩到的 Rust 概念

1. **`Formatter` 的 `0` 标志不是 `fill`**：它对应 `sign_aware_zero_pad()`，
   语义是“符号后补零”，和普通 fill 不同。
2. **`f.pad` 只处理 width / fill / align**：它不会自动加 `+`，也不会做千分位。
3. **`i64::MIN` 取绝对值会溢出**：必须用 `unsigned_abs()` 或先转 `i128`。
4. **整数除法/取模对负数的符号**：`-123 / 100 == -1`、`-123 % 100 == -23`；
   先把符号拆出来、用绝对值算元/分更稳。
5. **`sign_plus()`**：非负数要加 `+`，负数仍然是 `-`。

## 正确思路

```rust
let magnitude = self.cents.unsigned_abs();
let whole = group_digits(magnitude / 100);   // 每 3 位插逗号
let fraction = magnitude % 100;
let text = format!("{sign}{whole}.{fraction:02}");

if f.sign_aware_zero_pad() && f.align().is_none() {
    // 拆出符号，在符号后补 0，再交给 f.pad
}
f.pad(&text)
```

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补
