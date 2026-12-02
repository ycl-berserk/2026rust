# 题目：加共享锁读取文件

实现：

```rust
pub fn read_locked(path: &std::path::Path) -> std::io::Result<Option<String>>;
```

要求：

1. 以只读方式打开文件。
2. 尝试获取**共享锁**：
   - 拿到锁：读取全部内容，解锁，返回 `Ok(Some(text))`；
   - 锁被排他锁占用：返回 `Ok(None)`；
   - 其它 IO 错误：返回 `Err`。
3. 不得阻塞等待锁；文件不存在时返回 `Err`。
4. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
