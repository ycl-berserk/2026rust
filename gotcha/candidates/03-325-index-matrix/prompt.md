# 题目：整数容器的完整索引 trait 矩阵

实现：

```rust
pub struct Numbers(pub Vec<i32>);
```

必须实现**全部**下列索引（少一个就编译失败）：

1. `Index<usize>` / `IndexMut<usize>`：返回单个 `i32`。
2. `Index<Range<usize>>` / `IndexMut<Range<usize>>`：返回 `[i32]`。
3. `Index<RangeFrom<usize>>` / `IndexMut<RangeFrom<usize>>`。
4. `Index<RangeTo<usize>>` / `IndexMut<RangeTo<usize>>`。
5. `Index<RangeFull>` / `IndexMut<RangeFull>`。
6. `Index<RangeInclusive<usize>>` / `IndexMut<RangeInclusive<usize>>`。

只使用标准库；不得使用 `unsafe`。
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
