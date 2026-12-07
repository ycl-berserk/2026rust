# 题目：双文件共享锁清理 + 自定义 Hash 顺序

实现：

```rust
pub fn lock_both_shared(
    a: &std::fs::File,
    b: &std::fs::File,
) -> std::io::Result<bool>;

pub struct Pair {
    pub first: i32,
    pub second: i32,
}
```

要求：

1. `lock_both_shared`：依次尝试对 `a`、`b` 加共享锁；两个都拿到则解锁两个返回 `Ok(true)`；`a` 忙返回 `Ok(false)`；`a` 拿到但 `b` 忙必须解锁 `a` 再返回 `Ok(false)`。
2. `Pair` 必须**手写** `std::hash::Hash`，写入顺序固定为 **先 `second`、后 `first`**，两次都用 `state.write_i32`。
3. 都不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
