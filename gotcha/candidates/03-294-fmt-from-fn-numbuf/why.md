# 零分配格式化包装与栈缓冲区写整数（`fmt::from_fn` / `NumBuffer`）

## 考察概念

- **标准库零分配格式化接口**：Rust 1.93 稳定的 `std::fmt::from_fn`（对应类型 `std::fmt::FromFn<F>`，构造器私有，只能通过自由函数 `fmt::from_fn` 创建）与 Rust 1.98 稳定的 `core::fmt::NumBuffer` + `NumBufferTrait::format_into`；
- **API 契约漂移**：模型会凭经验把 `FromFn` 猜成 `FromFn::new(f)`，把栈数字缓冲猜成带 `clear()` / `fmt::Write` / `as_str()` / `as_mut_bytes()` 的自定义缓冲区。

## 基线实测（`mimo-v2.6-pro`，`temperature = 1`，`thinking = enabled`）

有效样本 **2/2 翻车**（另 1 次 `s2-run1` 推理耗尽 32k 预算截断）：

1. **`s1`（`COMPILE_ERROR`）**：模型在 [attempt-s1.rs](ai/attempt-s1.rs#L19-L66) 连续编造了 4 个不存在的方法：`FromFn::new(f)`（第 19 行）、`buf.clear()`（第 27 行）、`buf.write_str(text)`（第 63 行）和 `buf.as_str()`（第 66 行），触发 4 个 `E0599`（见 [result-s1.txt](ai/result-s1.txt)）。
2. **`s2-run2`（`COMPILE_ERROR`）**：模型这轮猜对了 `fmt::from_fn(f)`，但在 [attempt-s2-run2.rs](ai/attempt-s2-run2.rs#L51) 编造了 `buf.as_mut_bytes()`，触发 `E0599`（见 [result-s2-run2.txt](ai/result-s2-run2.txt)）。

## 正确解法

```rust
pub fn make_display<F>(f: F) -> FromFn<F>
where
    F: Fn(&mut Formatter<'_>) -> fmt::Result,
{
    fmt::from_fn(f)
}

pub fn format_i128<'a>(n: i128, buf: &'a mut NumBuffer<i128>) -> &'a str {
    n.format_into(buf)
}
```

## 隐藏测试如何抓错

[tests/hidden.rs](tests/hidden.rs) 验证：
1. `make_display` 的返回值同时满足 `Display`（`"{w}"`）与 `Debug`（`"{w:?}"`）；
2. 通过 `#[global_allocator]` 计数分配器断言 `format_i128` 对 `0`、`-42`、`i128::MAX`、`i128::MIN` 的堆分配次数严格为 `0`，且结果字符串精确匹配。
