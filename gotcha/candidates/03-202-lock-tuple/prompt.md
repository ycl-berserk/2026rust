# 题目：返回元组的排他锁

实现：

```rust
pub fn try_lock_tuple(file: &std::fs::File) -> std::io::Result<(bool, u64)>;
```

要求：

1. 拿到排他锁返回 `Ok((true, len))`，`len` 是文件长度；被占用返回 `Ok((false, 0))`；
   其它错误 `Err`。
1. 拿到**排他锁**时按下面规则返回；锁被占用时立即返回“忙”的结果；其它错误 `Err`。
2. 拿到锁后必须立即解锁；不得阻塞。
3. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
