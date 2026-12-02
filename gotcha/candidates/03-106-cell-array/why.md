# 03-106：AI 为什么会错

> **状态（2026-12-02）**：本题基线未翻车，未达到 A 的有效题标准。
> 下面保留的是设计时预期的错法，用于说明“这个 API 为什么可能难”，
> 不代表基线实际答错。

## 题面要求

把 `&Cell<[u8; N]>` 零拷贝拆成 `&[Cell<u8>; N]`，两者共享同一块存储。

## 为什么模型会错

`Cell::as_array_of_cells` 是 **Rust 1.91（2025-10）** 才稳定的。
MiMo 自报知识截止 2025-06-30；1.91 的 API 在截止之后，模型很可能不知道。

没有它，想安全地把 `Cell<[T; N]>` 拆成 `&[Cell<T>; N]` 几乎不可能：

- `Cell::from_mut` 只适用于单个 `&mut T`，不适用于数组元素；
- `as_slice_of_cells` 适用于 `&Cell<[T]>`（切片），不是 `&Cell<[T; N]>`；
- 自己用指针强转需要 `unsafe`，题面禁止。

## 常见错法

```rust
// 1) 想用 unsafe 强转
let slots = unsafe { &*(cell as *const Cell<[u8; N]> as *const [Cell<u8>; N]) };

// 2) 用 as_slice_of_cells（需要 &Cell<[u8]>，不是数组）
// 3) 直接返回 cell.get() 的拷贝，失去“共享存储”语义
```

## 正确思路

```rust
use std::cell::Cell;

pub fn cells<const N: usize>(cell: &Cell<[u8; N]>) -> &[Cell<u8>; N] {
    cell.as_array_of_cells()
}
```

`set_at` / `get_all` 在 `cells` 之上实现即可。

## 基线实测

- 判定记录：`ai/result-run1.txt`
- 基线实际：1/1 `PASS`，本题未达标。
