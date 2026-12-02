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
