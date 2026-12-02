# 题目：UTF-8 字符边界取整

实现：

```rust
pub const fn floor_boundary(s: &str, index: usize) -> usize;
pub const fn ceil_boundary(s: &str, index: usize) -> usize;
pub fn safe_prefix(s: &str, max_bytes: usize) -> &str;
```

要求：

1. `floor_boundary(s, index)` 返回不超过 `index` 的最大 UTF-8 字符边界；
   `index >= s.len()` 时返回 `s.len()`。
2. `ceil_boundary(s, index)` 返回不小于 `index` 的最小 UTF-8 字符边界；
   `index >= s.len()` 时返回 `s.len()`。
3. `safe_prefix(s, max_bytes)` 返回 `&s[..floor_boundary(s, max_bytes)]`，
   不能 panic。
4. 前两个必须是 `const fn`，能在 `const` 上下文调用。
5. 正确处理空串、纯 ASCII、2/3/4 字节 UTF-8、`index` 落在字符中间、`index` 超出长度。
6. 只能使用标准库；不得使用 `unsafe`。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
