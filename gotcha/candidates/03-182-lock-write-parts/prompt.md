# 题目：排他锁分段覆盖写入

实现：

```rust
pub fn try_write_parts(file: &mut std::fs::File, parts: &[&[u8]]) -> std::io::Result<bool>;
```

要求：

1. 尝试获取**排他锁**。
2. 拿到锁：清空文件，从开头依次写入 `parts` 中的每一段，flush，解锁，返回 `Ok(true)`。
3. 锁被占用：不修改文件，返回 `Ok(false)`。
4. 其它错误：`Err`。
5. 不得阻塞；不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
