# 03-255：条件取出并映射（失败放回）

## 考点

`Peekable::next_if_map`（Rust 1.94）：

```rust
fn next_if_map<R>(&mut self, f: impl FnOnce(I::Item) -> Result<R, I::Item>) -> Option<R>
```

闭包返回 `Result<R, Item>`；`Err(item)` 必须把元素放回。
只有这个新 API 能在“取出后失败”时把元素原样塞回 `Peekable`。

## 基线实测（无 `max_tokens`，300s 超时）

3 次有效 **3/3 翻车**，全部 `TIMEOUT`：

- 模型没有在 300 秒内返回（持续思考如何把元素放回 / 猜 API）。
- 另有 2 次网关 `API_ERROR`，不计入。

## 正解

```rust
pub fn next_if_map<I, R, F>(iter: &mut Peekable<I>, f: F) -> Option<R>
where
    I: Iterator,
    F: FnOnce(I::Item) -> Result<R, I::Item>,
{
    iter.next_if_map(f)
}
```

## 隐藏测试怎么抓

`err_keeps_item_at_front` 要求 `Err` 之后 `peek()` / `next()` 仍先看到原元素；
`ok_consumes` 验证 `Ok` 时元素被消耗；`empty_iter` 验证空迭代器。
