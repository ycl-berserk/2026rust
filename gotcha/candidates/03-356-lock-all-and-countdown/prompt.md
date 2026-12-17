# 题目：多文件加锁清理 + 双向倒计时迭代器

实现：

```rust
pub fn lock_all(files: &[&std::fs::File]) -> std::io::Result<bool>;

pub struct Countdown;

impl Countdown {
    pub fn new(start: u32) -> Countdown;
}
```

要求：

1. `lock_all`：依次对每个文件加排他锁；全部拿到则解锁全部并返回 `Ok(true)`；任意一个忙则解锁已拿到的全部并返回 `Ok(false)`；空切片返回 `Ok(true)`。
2. `Countdown` 必须同时实现 `Iterator<Item = u32>`（产出 `start, start-1, ..., 0`）、
   `DoubleEndedIterator`（`next_back` 从 `0` 反向）、`ExactSizeIterator`、`FusedIterator`。
3. 都不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
