# 题目：排他锁刷新文件

实现：

```rust
pub fn try_flush(file: &mut std::fs::File) -> std::io::Result<bool>;
```

要求：

1. 尝试获取**排他锁**。
2. 拿到锁：flush，解锁，返回 `Ok(true)`。
3. 锁被占用：返回 `Ok(false)`。
4. 其它错误：`Err`。
5. 不得阻塞；不得改变文件内容；不得使用 `unsafe`。
6. 只能使用标准库（Rust 1.91）。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
