# 题目：双文件共享锁清理 + 带校验的区间转换

实现：

```rust
pub fn lock_both_shared(
    a: &std::fs::File,
    b: &std::fs::File,
) -> std::io::Result<bool>;

pub struct Interval {
    pub start: i32,
    pub end: i32,
}
```

要求：

1. `lock_both_shared`：依次尝试对 `a`、`b` 加共享锁；两个都拿到则解锁两个并返回 `Ok(true)`；`a` 忙则不碰 `b` 返回 `Ok(false)`；`a` 拿到但 `b` 忙则**必须解锁 `a`** 再返回 `Ok(false)`。
2. `Interval` 必须 `#[derive(Debug, PartialEq, Eq)]`，并实现 `TryFrom<(i32, i32)>` 与 `TryFrom<[i32; 2]>`，`Error = &'static str`；`start > end` 返回 `Err`。
3. 都不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
