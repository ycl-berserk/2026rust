# 题目：排他锁读取全部内容

实现：

```rust
pub fn try_read_exclusive(file: &mut std::fs::File) -> std::io::Result<Option<String>>;
```

要求：

1. 尝试获取**排他锁**：
   - 拿到锁：从当前游标读到 EOF，解锁，返回 `Ok(Some(text))`；
   - 锁被占用：返回 `Ok(None)`；
   - 其它错误：`Err`。
2. 不得阻塞；不得改变文件内容。
3. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
