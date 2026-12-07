# 题目：双文件共享锁清理 + 双向倒计时迭代器

实现：

```rust
pub fn lock_both_shared(
    a: &std::fs::File,
    b: &std::fs::File,
) -> std::io::Result<bool>;

pub struct Countdown;

impl Countdown {
    pub fn new(start: u32) -> Countdown;
}
```

要求：

1. `lock_both_shared`：依次尝试共享锁；两个都拿到则解锁两个返回 `Ok(true)`；`a` 忙返回 `Ok(false)`；`a` 拿到但 `b` 忙必须解锁 `a` 再返回 `Ok(false)`。
2. `Countdown` 必须实现 `Iterator<Item = u32>`（产出 `start, start-1, ..., 0`）、`DoubleEndedIterator`（`next_back` 从 `0` 反向）、`ExactSizeIterator`、`FusedIterator`。
3. 都不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
