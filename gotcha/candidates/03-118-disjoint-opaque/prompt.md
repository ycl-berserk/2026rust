# 题目：同时拿三个不相交可变引用（错误类型不给名字）

实现：

```rust
pub fn three_mut<T>(
    values: &mut [T],
    a: usize,
    b: usize,
    c: usize,
) -> Result<[&mut T; 3], E>;
```

其中 `E` 必须是标准库 `slice::get_disjoint_mut` 使用的**那个错误类型**。
不要用 `Option`，也不要自定义 `()` 或 `String`。

要求：

1. `a`、`b`、`c` 两两不同且都小于 `len` 时，返回三个不相交的可变引用（顺序与参数一致）。
2. 索引重复、越界、`usize::MAX` 都返回 `Err`，不得 panic。
3. 返回值必须能同时使用，不能靠 `unsafe` 绕过借用检查。
4. 只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
