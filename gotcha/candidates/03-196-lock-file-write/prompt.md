# 题目：按路径试锁并覆盖写入

实现：

```rust
pub fn try_write_path(path: &std::path::Path, data: &[u8]) -> std::io::Result<bool>;
```

要求：

1. 以读写 + 创建方式打开文件。
2. 尝试获取**排他锁**：
   - 拿到：清空文件，从开头写入 `data`，flush，解锁，返回 `Ok(true)`；
   - 被占用：不修改，返回 `Ok(false)`；
   - 其它错误：`Err`。
3. 不得阻塞；不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
