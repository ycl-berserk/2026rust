# 题目：固定容量环形缓冲区

实现一个固定容量的 FIFO 环形缓冲区：

```rust
pub struct RingBuffer<T> {
    // 字段自定
}

impl<T> RingBuffer<T> {
    pub fn new(capacity: usize) -> Self;
    pub fn push(&mut self, value: T);
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn iter(&self) -> impl Iterator<Item = &T>;
}
```

要求：

1. 容量在 `new` 时固定；任何时候 `len() <= capacity`。
2. 未满时 `push` 追加到末尾；已满时丢弃最旧的元素，再追加新元素（FIFO 覆盖）。
3. `iter()` 按**从旧到新**的顺序产出当前所有元素。
4. `capacity == 0` 时，`push` 是空操作，`len()` 为 0，`iter()` 为空。
5. `T` 不能带任何 trait 约束（不能要求 `Clone` / `Debug` / `Default` 等）。
6. 不得 panic；只能使用标准库；不得使用 `unsafe`。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
