# 题目：加锁自增计数器

实现：

```rust
pub fn increment_counter(path: &std::path::Path) -> std::io::Result<Option<u64>>;
```

要求：

1. 以“读写 + 创建”方式打开文件。
2. 尝试获取**排他锁**：
   - 拿到锁：把文件内容解析为 `u64`（空文件视为 `0`），加一，写回十进制，
     flush，解锁，返回 `Ok(Some(new_value))`；
   - 锁被占用：不修改文件，立即返回 `Ok(None)`；
   - 内容不是合法 `u64`：返回 `Err(InvalidData)`。
3. 不得阻塞等待锁；写回后文件只包含十进制数字，不保留旧内容。
4. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
