# 题目：排他锁覆盖写入

实现：

```rust
pub fn try_write(file: &mut std::fs::File, data: &[u8]) -> std::io::Result<bool>;
```

要求：

1. 尝试获取**排他锁**：
   - 拿到锁：清空文件，从开头写入 `data`，flush，解锁，返回 `Ok(true)`；
   - 锁被占用：不修改文件，返回 `Ok(false)`；
   - 其它错误：`Err`。
2. 不得阻塞；不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
3. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
