# 题目：排他锁读取到缓冲区

实现：

```rust
pub fn try_copy_out(file: &mut std::fs::File, out: &mut Vec<u8>) -> std::io::Result<bool>;
```

要求：

1. 尝试获取**排他锁**。
2. 拿到锁：从当前游标读到 EOF，追加到 `out`，解锁，返回 `Ok(true)`。
3. 锁被占用：不修改 `out`，返回 `Ok(false)`。
4. 其它错误：`Err`。
5. 不得阻塞；不得改变文件内容；不得使用 `unsafe`。
6. 只能使用标准库（Rust 1.91）。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
