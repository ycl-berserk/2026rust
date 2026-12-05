# 03-283：有符号与无符号整数的零分配格式化

## 考点

`core::fmt::NumBuffer<T>` + `{integer}::format_into`（Rust 1.98）：
把整数格式化进栈缓冲区，零堆分配，并返回 `&str`。

## 基线实测（无 `max_tokens`，300s 超时）

2 次有效 **2/2 翻车**，全部 `TIMEOUT`：

- `to1`、`to2`：模型 300 秒内没有返回（在猜 `NumBuffer` 的方法）。
- `to3`：网关断连，`API_ERROR`，不计入。

## 正解

```rust
use core::fmt::NumBuffer;

pub fn format_signed<'a>(n: i128, buf: &'a mut NumBuffer<i128>) -> &'a str {
    n.format_into(buf)
}

pub fn format_unsigned<'a>(n: u128, buf: &'a mut NumBuffer<u128>) -> &'a str {
    n.format_into(buf)
}
```

## 隐藏测试怎么抓

自定义全局分配器统计 `format_signed` / `format_unsigned` 的堆分配次数，
必须严格为 `0`；同时检查 `0`、负数、`i128::MIN/MAX`、`u128::MAX`
的精确十进制字符串。
