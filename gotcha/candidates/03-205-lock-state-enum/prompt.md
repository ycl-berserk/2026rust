# 题目：枚举锁状态

实现：

```rust
pub enum LockState { Free, Busy }

pub fn lock_state(file: &std::fs::File) -> std::io::Result<LockState>;
```

要求：

1. 尝试获取**排他锁**：拿到锁后立即解锁，返回 `LockState::Free`；被挡住返回 `LockState::Busy`。
2. 其它错误返回 `Err`；不得阻塞；不得使用 `unsafe`。
3. 只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
