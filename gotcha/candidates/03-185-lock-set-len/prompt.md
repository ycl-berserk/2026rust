# 题目：排他锁设置文件长度

实现：

```rust
pub fn try_set_len(file: &std::fs::File, len: u64) -> std::io::Result<bool>;
```

要求：

1. 尝试获取**排他锁**。
2. 拿到锁：把文件长度设为 `len`，解锁，返回 `Ok(true)`。
3. 锁被占用：不修改文件，返回 `Ok(false)`。
4. 其它错误：`Err`。
5. 不得阻塞；不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
