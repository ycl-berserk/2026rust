# 03-254：拆开 Box 并保留同一块分配

## 考点

`Box::take`（Rust 1.100）：返回 `(T, Box<MaybeUninit<T>>)`，
并且必须复用原来的堆分配；`*boxed` + 新 `Box` 会换地址。

## 基线实测（无 `max_tokens`，300s 超时）

3 次 **3/3 翻车**：

- `to1`、`to2`：`TIMEOUT`（模型持续 thinking，300 秒不返回）。
- `to3`：`TEST_FAIL`，模型在 `lib.rs:19` 直接 panic，3 个隐藏测试全挂。

## 正解

```rust
pub fn take<T>(boxed: Box<T>) -> (T, Box<std::mem::MaybeUninit<T>>) {
    Box::take(boxed)
}
```

## 隐藏测试怎么抓

`moves_value_and_reuses_allocation` 比较返回的 `Box<MaybeUninit<T>>`
与原 `Box` 的地址，必须相同；`works_with_string` 与
`uninit_box_is_writable` 验证值移动和后续写入。
