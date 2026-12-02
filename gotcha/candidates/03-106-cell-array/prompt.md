# 题目：把 `Cell<[u8; N]>` 拆成逐元素的 Cell（Rust 1.91）

实现：

```rust
pub fn cells<const N: usize>(cell: &std::cell::Cell<[u8; N]>) -> &[std::cell::Cell<u8>; N];
pub fn set_at<const N: usize>(cell: &std::cell::Cell<[u8; N]>, index: usize, value: u8) -> bool;
pub fn get_all<const N: usize>(cell: &std::cell::Cell<[u8; N]>) -> [u8; N];
```

要求：

1. `cells` 返回 `&[Cell<u8>; N]`，这些 `Cell<u8>` 必须与原来的 `Cell<[u8; N]>` **共享同一块存储**：
   修改任意一个元素，`cell.get()` 立刻能看到。
2. `set_at`：`index < N` 时写入并返回 `true`；越界返回 `false`，**不得 panic**。
3. `get_all` 返回当前数组的拷贝。
4. `N == 0` 也要正确。
5. 只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
