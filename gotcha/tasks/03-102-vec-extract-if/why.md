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
