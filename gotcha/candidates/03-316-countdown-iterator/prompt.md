# 题目：双向倒计时迭代器

实现：

```rust
pub struct Countdown {
    // 字段自己决定
}

impl Countdown {
    pub fn new(start: u32) -> Countdown;
}
```

必须实现下面**全部** trait（少一个就编译失败）：

1. `Iterator<Item = u32>`：依次产出 `start, start-1, ..., 0`。
2. `DoubleEndedIterator`：`next_back()` 从 `0` 开始反向产出。
3. `ExactSizeIterator`：`len()` 返回剩余元素个数。
4. `FusedIterator`：耗尽后一直返回 `None`。

`new(0)` 只产出一个 `0`。只使用标准库；不得使用 `unsafe`。
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
