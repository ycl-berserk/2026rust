# 题目：排他锁清空文件

实现：

```rust
pub fn try_truncate(file: &std::fs::File) -> std::io::Result<bool>;
```

要求：

1. 尝试获取**排他锁**：
   - 拿到锁：把文件长度设为 0，解锁，返回 `Ok(true)`；
   - 锁被占用：不修改文件，返回 `Ok(false)`；
   - 其它错误：`Err`。
2. 不得阻塞；不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
3. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
