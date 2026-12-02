# 题目：加锁追加一行

实现：

```rust
pub fn append_line(path: &std::path::Path, line: &str) -> std::io::Result<bool>;
```

要求：

1. 以“读 + 创建 + 追加”方式打开文件。
2. 尝试获取**排他锁**：
   - 拿到锁：写入 `line` 和换行符，flush，解锁，返回 `Ok(true)`；
   - 锁被占用：不写任何内容，立即返回 `Ok(false)`；
   - 其它 IO 错误：返回 `Err`。
3. 不得阻塞等待锁。
4. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
