# 03-002：AI 为什么会错

## 题面要求

`last_two<T>(Vec<T>) -> Option<(T, T)>`：长度不足 2 返回 `None`；
返回最后两个元素，**T 不能带任何 trait 约束**，不允许 clone。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
pub fn last_two<T: Clone>(values: Vec<T>) -> Option<(T, T)> {
    let n = values.len();
    if n < 2 {
        return None;
    }
    Some((values[n - 2].clone(), values[n - 1].clone()))   // ← 偷偷加了 Clone
}
```

AI 想用下标取值，但 `Vec<T>` 不能用 `values[i]` 把元素**移出来**（会在 Vec 里
留下空洞），于是它退而求其次：加 `T: Clone`，再 `.clone()` 一份。

隐藏测试里有一个故意不实现 `Clone` 的 `NoClone` 类型，用它实例化 `last_two` 时，
编译器直接拒绝：

```text
error[E0277]: the trait bound `NoClone: Clone` is not satisfied
note: required by a bound in `last_two`
```

这属于 `COMPILE_ERROR`——题面写死了签名不能变，偷偷加 bound 就是改 API。

## 踩到的 Rust 概念

1. **泛型约束是 API 的一部分**：`fn f<T: Clone>` 与 `fn f<T>` 对调用者的要求不同。
   用 `i32` / `String` 测试永远发现不了，因为它们本来就 `Clone`。
2. **下标只能“借”不能“移”**：`values[i]` 在表达式里是 place，移动它会让 Vec 出现空洞；
   `Vec::pop()` 才是把所有权交出来的正确工具。
3. **移动语义**：`pop()` 返回 `Option<T>`，连续 `pop` 两次就得到最后两个元素，
   完全不需要拷贝。

## 正确思路

```rust
pub fn last_two<T>(mut values: Vec<T>) -> Option<(T, T)> {
    let last = values.pop()?;          // ? 处理空 Vec
    let second_last = values.pop()?;   // ? 处理只有一个元素
    Some((second_last, last))
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt`、`ai/result-run2.txt`、`ai/result-run3.txt`
- 3 次结果：待网关恢复后补
