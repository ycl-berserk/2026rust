# 题目：加锁后追加字节

实现：

```rust
pub fn try_append(file: &std::fs::File, data: &[u8]) -> std::io::Result<bool>;
```

要求：

1. 尝试获取**排他锁**：
   - 拿到锁：把 `data` 写到当前游标位置，flush，解锁，返回 `Ok(true)`；
   - 锁被占用：不写，立即返回 `Ok(false)`；
   - 其它错误：`Err`。
2. 不得阻塞等待锁。
3. 调用者会把文件以追加方式打开；函数不需要自己打开文件。
4. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
