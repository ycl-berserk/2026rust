# 组合题：AI 为什么会错

> 本题由多个独立部分组成；任何一处错误都会让隐藏测试失败。


## 第 1 部分

# 03-101：AI 为什么会错

## 题面要求

`chunks3` / `rchunks3` 返回 `&[[i32; 3]]` 和余数切片，零分配、零 unsafe。

## 为什么模型会错

`slice::as_chunks` / `as_rchunks` 是 **Rust 1.88（2025-06）** 才稳定的 API，
MiMo 的知识截止是 2024-12，训练集里没有。

没有这个 API，想在**不分配、不用 unsafe** 的前提下把 `&[i32]` 变成
`&[[i32; 3]]` 是做不到的：`chunks_exact(3)` 只能给你 `&[i32]`，
`try_into()` 每个块又会要求 `Copy`/分配，签名对不上。

## 常见错法

```rust
// 1) 用 chunks_exact，返回类型对不上
pub fn chunks3(values: &[i32]) -> (&[[i32; 3]], &[i32]) {
    let chunks = values.chunks_exact(3);   // Item = &[i32]，不是 &[i32; 3]
    ...
}

// 2) 想用 unsafe 强转
let chunks = unsafe { std::slice::from_raw_parts(values.as_ptr() as *const [i32; 3], ...) };

// 3) 把 rchunks 的余数顺序写反
// as_rchunks 返回的是 (前面的余数, 后面的块)，不是 (块, 余数)
```

## 正确思路

```rust
pub fn chunks3(values: &[i32]) -> (&[[i32; 3]], &[i32]) {
    values.as_chunks::<3>()
}

pub fn rchunks3(values: &[i32]) -> (&[i32], &[[i32; 3]]) {
    values.as_rchunks::<3>()
}
```

注意 `as_rchunks` 的返回顺序：**余数在前，块在后**。

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补

## 第 2 部分

# 03-102：AI 为什么会错

## 题面要求

返回 `std::vec::ExtractIf`，惰性抽取偶数；提前 drop 时未访问的偶数要保留。

## 为什么模型会错

`Vec::extract_if` 是 **Rust 1.87（2025-05）** 才稳定的，而且到 **1.91** 签名已经变成：

```rust
pub fn extract_if<F, R>(&mut self, range: R, filter: F) -> ExtractIf<'_, T, F, A>
where
    F: FnMut(&mut T) -> bool,
    R: RangeBounds<usize>,
```

注意两个容易踩的点：

1. 不是 `extract_if(filter)`，而是 `extract_if(range, filter)`；
2. filter 的参数是 `&mut T`，不是 `&T`。

MiMo 截止 2024-12，既不知道这个 API，更不知道 1.91 的新签名。

## 常见错法

```rust
// 1) 用 1.87 的旧签名
values.extract_if(is_even)          // ← 少一个 range 参数

// 2) filter 写成 &T
fn is_even(value: &i32) -> bool { ... }
values.extract_if(.., is_even)      // ← 要求 &mut i32

// 3) 用 retain + drain 自己包一层
// 返回类型不是 std::vec::ExtractIf，签名对不上
```

## 正确思路

```rust
fn is_even(value: &mut i32) -> bool {
    *value % 2 == 0
}

pub fn drain_evens(values: &mut Vec<i32>) -> std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool> {
    values.extract_if(.., is_even)
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补

## 第 3 部分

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
