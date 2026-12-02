# 题目：排他锁读取元数据

实现：

```rust
pub fn try_lock_metadata(file: &std::fs::File) -> std::io::Result<Option<(u64, bool)>>;
```

要求：

1. 尝试获取**排他锁**。
2. 拿到锁：返回 `Ok(Some((len, len == 0)))`，其中 `len` 是文件长度，然后解锁。
3. 锁被占用：返回 `Ok(None)`。
4. 其它错误：`Err`。
5. 不得阻塞；不得改变文件内容；不得使用 `unsafe`。
6. 只能使用标准库（Rust 1.91）。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
