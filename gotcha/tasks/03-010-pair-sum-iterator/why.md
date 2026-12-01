# 03-010：AI 为什么会错

## 题面要求

自定义 `PairSum` 迭代器：相邻两数相加、忽略落单尾元素、用 `i64` 防溢出；
`size_hint` 必须精确，`ExactSizeIterator::len()` 也必须精确；迭代过程不得分配。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
impl<'a> Iterator for PairSum<'a> {
    type Item = i64;

    fn next(&mut self) -> Option<i64> {
        // ... 正确产出 ...
    }

    // ← 没有实现 size_hint
}

impl<'a> ExactSizeIterator for PairSum<'a> {}
```

`Iterator` 的默认 `size_hint` 是 `(0, None)`，`ExactSizeIterator::len()` 的默认
实现又直接读 `size_hint`，于是：

```text
assertion `left == right` failed
  left: (0, None)
 right: (2, Some(2))
```

题面专门写了「size_hint 必须精确」，但 AI 经常只实现 `next`，把 `ExactSizeIterator`
当成一个空 `impl` 就交差。另外两个常见错点：

- 用 `i32` 相加：`i32::MAX + i32::MAX` 在 debug 下 panic；
- `size_hint` 写成 `(len / 2, None)` 或忘记减去已消费的项，消费到一半就错。

## 踩到的 Rust 概念

1. **`Iterator` 是一份协议**：`next` 只负责产出，`size_hint` / `len` / `count`
   都有各自的契约，默认实现不一定正确。
2. **`size_hint` 的语义**：返回 `(下界, 上界)`，必须是**剩余**元素数；
   对本迭代器上下界相同，返回 `(remaining, Some(remaining))`。
3. **`ExactSizeIterator`**：要求 `size_hint` 上下界相等且精确；`len()` 默认取
   `size_hint().0`，所以实现好 `size_hint` 就够了。
4. **迭代器不拥有数据**：`PairSum<'a>` 借一个 `&'a [i32]`，`next` 只移动内部下标，
   不需要 `Vec`，自然零分配。
5. **`i64` 中间类型**：两个 `i32` 相加可能超出 `i32`，提升到 `i64` 再相加。

## 正确思路

```rust
fn size_hint(&self) -> (usize, Option<usize>) {
    let remaining = (self.values.len() - self.index) / 2;
    (remaining, Some(remaining))
}
```

`next` 每次 `index += 2`，所以 `(len - index) / 2` 正好是还没产出的对数；
`index` 超过 `len` 时（奇尾）也自动变成 0。

## 基线实测

- 判定记录：`ai/result-run1.txt`、`ai/result-run2.txt`、`ai/result-run3.txt`
- 3 次结果：待网关恢复后补
