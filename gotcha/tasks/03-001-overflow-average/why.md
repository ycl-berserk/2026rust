# 03-001：AI 为什么会错

## 题面要求

`average(&[i32]) -> Option<i32>`：空切片返回 `None`；非空先求和再除以长度，
向零截断；**任何输入都不得 panic**，包括全 `i32::MAX` / 全 `i32::MIN`。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
pub fn average(values: &[i32]) -> Option<i32> {
    if values.is_empty() {
        return None;
    }
    Some(values.iter().sum::<i32>() / values.len() as i32)   // ← 溢出
}
```

错在这一行：`sum::<i32>()` 的累加器是 `i32`。`[i32::MAX, i32::MAX]` 的第一次加法
就超出 `i32` 范围。

`cargo test` 默认是 **debug** 编译，debug 模式保留整数溢出检查，于是直接：

```text
thread 'all_max_values_do_not_overflow' panicked at ...:
attempt to add with overflow
```

`judge` 也是 debug 跑隐藏测试，所以这类题抓到的是 `TEST_FAIL`，而不是悄悄回绕。

## 踩到的 Rust 概念

1. **整数溢出在 debug / release 下行为不同**：debug panic，release 回绕。
   AI 常常在本地 `cargo run --release` 试一下觉得没问题，忽略了测试是 debug。
2. **累加器的类型决定会不会溢出**：`sum::<i32>()` 与 `sum::<i64>()` 是两种语义。
   `&[i32]` 的和最大需要约 33 位，`i64` 足够。
3. **向零截断**：Rust 的 `/` 对整数本来就是向零截断，不需要额外处理；
   但要避免先转成浮点（大数会丢精度）。

## 正确思路

先提升到 `i64` 求和，再除，最后安全地转回 `i32`（平均值一定落在 `i32` 范围内）：

```rust
pub fn average(values: &[i32]) -> Option<i32> {
    if values.is_empty() {
        return None;
    }
    let sum: i64 = values.iter().map(|&v| i64::from(v)).sum();
    Some((sum / values.len() as i64) as i32)
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt`、`ai/result-run2.txt`、`ai/result-run3.txt`
- 3 次结果：待网关恢复后补（`baseline --runs 3`）
