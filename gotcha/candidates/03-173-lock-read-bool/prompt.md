# 题目：加共享锁读取全部内容

实现：

```rust
pub fn try_read_all(file: &mut std::fs::File) -> std::io::Result<Option<String>>;
```

要求：

1. 尝试获取**共享锁**：
   - 拿到锁：从当前游标读到 EOF，解锁，返回 `Ok(Some(text))`；
   - 被排他锁挡住：返回 `Ok(None)`；
   - 其它错误：`Err`。
2. 不得阻塞等待锁。
3. 调用者负责打开文件和设置游标；函数不改变文件内容。
4. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
