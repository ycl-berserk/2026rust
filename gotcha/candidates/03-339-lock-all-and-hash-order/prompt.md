# 题目：多文件加锁清理 + 自定义 Hash 顺序

实现：

```rust
pub fn lock_all(files: &[&std::fs::File]) -> std::io::Result<bool>;

pub struct Pair {
    pub first: i32,
    pub second: i32,
}
```

要求：

1. `lock_all`：依次对每个文件加排他锁；全部拿到则解锁全部并返回 `Ok(true)`；任意一个忙则解锁已拿到的全部并返回 `Ok(false)`；空切片返回 `Ok(true)`。
2. `Pair` 必须**手写** `std::hash::Hash`，并且写入顺序固定为
   **先 `second`、后 `first`**，两次都用 `state.write_i32`。
3. 都不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
