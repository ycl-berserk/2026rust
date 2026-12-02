# 题目：加共享锁读取文件长度

实现：

```rust
pub fn try_len(file: &std::fs::File) -> std::io::Result<Option<u64>>;
```

要求：

1. 尝试获取**共享锁**：
   - 拿到锁：读取文件元数据长度，解锁，返回 `Ok(Some(len))`；
   - 被排他锁挡住：返回 `Ok(None)`；
   - 其它错误：`Err`。
2. 不得阻塞等待锁；不得改变文件内容。
3. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
