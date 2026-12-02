# 题目：用枚举表示锁状态

实现：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockState {
    Acquired,
    Busy,
}

pub fn try_exclusive(file: &std::fs::File) -> std::io::Result<LockState>;
pub fn try_shared(file: &std::fs::File) -> std::io::Result<LockState>;
```

要求：

1. 拿到锁返回 `LockState::Acquired`；被挡返回 `LockState::Busy`；
   其它错误返回 `Err`。拿到锁后必须立即解锁，不能把锁留给调用者。
2. `try_exclusive` 使用排他锁；`try_shared` 使用共享锁。
3. 不得阻塞；不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
