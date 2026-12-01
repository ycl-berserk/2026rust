# 03-009：AI 为什么会错

## 题面要求

固定容量 FIFO 环形缓冲区：满了覆盖最旧的元素；`capacity == 0` 时 `push` 是空操作；
`iter()` 从旧到新；`T` 不能带任何 trait 约束。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
pub fn push(&mut self, value: T) {
    if self.data.len() < self.capacity {
        self.data.push(value);
    } else {
        self.data[self.start] = value;
        self.start = (self.start + 1) % self.capacity;   // ← capacity 为 0 时
    }
}
```

容量大于 0 时完全正确；一旦 `new(0)`：

- `0 < 0` 为假，走进 `else`；
- `self.data[0] = value` 对空 `Vec` 直接下标越界 panic。

如果先写 `% self.capacity`，则是：

```text
attempt to calculate the remainder with a divisor of zero
```

两种都是 `TEST_FAIL`。另外，环形缓冲区**回绕后的顺序**也是常见错点：
直接用 `VecDeque` 却不处理覆盖，或者用 `Vec` + `remove(0)`（虽然顺序对，但每次 O(n)，
且题面要求固定容量、不额外增长）。

## 踩到的 Rust 概念

1. **取模 / 除法的零边界**：`% 0` 是 panic，不是 0；所有用容量做模运算的地方
   都要先处理 `capacity == 0`。
2. **索引访问会 panic**：`vec[i]` 对越界直接 panic；空 Vec 的 `[0]` 同样。
3. **环形缓冲区的逻辑下标**：物理下标是 `(start + offset) % capacity`，
   `start` 指向最旧元素；覆盖时先写 `data[start]` 再前移 `start`。
4. **`iter()` 的两段拼接**：`data[start..]` 是较旧的一段，`data[..start]` 是
   回绕后的较新一段，顺序不能反。
5. **不要为 `T` 加约束**：`Vec<T>` 本身不需要 `Clone`/`Debug`，实现也不应该需要。

## 正确思路

```rust
pub fn push(&mut self, value: T) {
    if self.capacity == 0 {
        return;                                  // 先挡住 0 容量
    }
    if self.data.len() < self.capacity {
        self.data.push(value);
    } else {
        self.data[self.start] = value;
        self.start = (self.start + 1) % self.capacity;
    }
}

pub fn iter(&self) -> impl Iterator<Item = &T> {
    self.data[self.start..]
        .iter()
        .chain(self.data[..self.start].iter())
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt`、`ai/result-run2.txt`、`ai/result-run3.txt`
- 3 次结果：待网关恢复后补
