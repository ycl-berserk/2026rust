# 题目：三种锁状态查询 + 可计数 Waker

实现：

```rust
pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool>;
pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool>;
pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)>;

use std::sync::atomic::AtomicUsize;
use std::task::Waker;

pub struct WakeCounter {
    pub count: AtomicUsize,
}

impl WakeCounter {
    pub fn new() -> WakeCounter;
}

pub fn make_waker(counter: std::sync::Arc<WakeCounter>) -> Waker;
```

要求：

1. `exclusive_ok`：尝试排他锁；拿到后立即解锁并返回 `Ok(true)`；被挡住返回 `Ok(false)`；其它错误返回 `Err`。
2. `shared_ok`：尝试共享锁；拿到后立即解锁并返回 `Ok(true)`；被挡住返回 `Ok(false)`；其它错误返回 `Err`。
3. `busy_len`：尝试排他锁；拿到后立即解锁并返回 `Ok((false, 文件当前字节长度))`；被挡住返回 `Ok((true, 0))`；其它错误返回 `Err`。
4. `WakeCounter` 通过 `std::task::Wake` 计数；`make_waker` 返回由该 `Arc` 构造的 `Waker`；每次 `wake` / `wake_by_ref` 都 `count += 1`。
5. 三个锁函数都不得阻塞；都不使用 `unsafe`，只能使用标准库。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
