# 题目：位集合的完整运算符矩阵

实现：

```rust
pub struct Bits(pub u64);

impl Bits {
    pub fn new(value: u64) -> Bits;
}
```

必须实现**全部**下列运算符（少一个就编译失败）：

1. `BitAnd`、`BitOr`、`BitXor`：每种都支持
   `Bits op Bits`、`Bits op &Bits`、`&Bits op Bits`、`&Bits op &Bits`。
2. `Not`：`!Bits`、`!&Bits`。
3. `Shl<u32>`、`Shr<u32>`：`Bits << u32`、`&Bits << u32`、`Bits >> u32`、`&Bits >> u32`。
4. `BitAndAssign`、`BitOrAssign`、`BitXorAssign`：接受 `Bits` 和 `&Bits`。

所有结果都是 `Bits`；只使用标准库；不得使用 `unsafe`。
只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
