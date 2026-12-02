# 03-110：AI 为什么会错

## 题面要求

`three_mut` 一次性返回三个不相交的 `&mut T`；索引重复或越界返回错误，不能 panic。

## 为什么模型会错

`slice::get_disjoint_mut` 是 **Rust 1.86（2025-04）** 才稳定的，
MiMo 截止 2024-12 不知道；而且到 **1.91** 它的返回类型是：

```rust
pub fn get_disjoint_mut<const N: usize>(
    &mut self,
    indices: [usize; N],
) -> Result<[&mut T; N], GetDisjointMutError>
```

不是很多人以为的 `Option`，而是 **`Result` + 新的 `GetDisjointMutError` 类型**。

## 常见错法

```rust
// 1) 以为返回 Option
match values.get_disjoint_mut([a, b, c]) {
    Some(refs) => ...,
    None => ...,
}

// 2) 用 split_at_mut 手写，索引重复时很难判、还容易写出 unsafe
// 3) 用 unsafe 的裸指针绕过借用检查
```

## 正确思路

```rust
pub fn three_mut<T>(
    values: &mut [T],
    a: usize,
    b: usize,
    c: usize,
) -> Result<[&mut T; 3], std::slice::GetDisjointMutError> {
    values.get_disjoint_mut([a, b, c])
}
```

隐藏测试会检查：正常索引能同时改三个位置；重复索引、越界、`usize::MAX`
都返回 `Err`，且不 panic。

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补
