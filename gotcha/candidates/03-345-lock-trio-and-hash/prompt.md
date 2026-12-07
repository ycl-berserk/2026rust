# 题目：三种锁状态查询 + 自定义 Hash 顺序

实现：

```rust
pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool>;
pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool>;
pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)>;

pub struct Pair {
    pub first: i32,
    pub second: i32,
}
```

要求：

1. `exclusive_ok`：尝试排他锁；拿到后立即解锁并返回 `Ok(true)`；被挡住返回 `Ok(false)`；其它错误返回 `Err`。
2. `shared_ok`：尝试共享锁；拿到后立即解锁并返回 `Ok(true)`；被挡住返回 `Ok(false)`；其它错误返回 `Err`。
3. `busy_len`：尝试排他锁；拿到后立即解锁并返回 `Ok((false, 文件当前字节长度))`；被挡住返回 `Ok((true, 0))`；其它错误返回 `Err`。
4. `Pair` 必须**手写** `std::hash::Hash`，写入顺序固定为 **先 `second`、后 `first`**，两次都用 `state.write_i32`。
5. 三个锁函数都不得阻塞；都不使用 `unsafe`，只能使用标准库。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
