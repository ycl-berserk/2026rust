# 题目：std 新 API 三件套

实现下面三个函数（都必须使用 Rust 1.91 的标准库；不得使用 `unsafe`）：

```rust
pub fn chunks3(values: &[i32]) -> (&[[i32; 3]], &[i32]);

pub fn drain_evens(
    values: &mut Vec<i32>,
) -> std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool>;

pub fn three_mut<T>(
    values: &mut [T],
    a: usize,
    b: usize,
    c: usize,
) -> Result<[&mut T; 3], std::slice::GetDisjointMutError>;
```

## chunks3

1. 从前往后把切片切成 `[i32; 3]` 的块，余数放在第二项。
2. 空切片、长度 < 3、恰好整除都要正确。
3. 返回值必须借用自 `values`；不得分配；不得使用 `unsafe`。

## drain_evens

1. 返回值必须是标准库的 `std::vec::ExtractIf`，不能自己包一层。
2. 惰性抽取偶数：每 `next()` 一次移除并返回一个偶数。
3. 未访问的偶数、所有奇数都留在 `Vec` 里；迭代器提前 drop 时不能删除剩余元素。

## three_mut

1. `a`、`b`、`c` 两两不同且都小于 `len` 时，返回三个不相交的可变引用（顺序与参数一致）。
2. 索引重复、越界、`usize::MAX` 都返回 `Err`，不得 panic。
3. 返回值必须能同时使用，不能靠 `unsafe` 绕过借用检查。

## 通用要求

- 只能使用标准库；不得使用 `unsafe`。
- `Cargo.toml` 已写 `rust-version = "1.91"`。
- 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
