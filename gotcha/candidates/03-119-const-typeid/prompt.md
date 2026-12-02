# 题目：const 上下文里的 TypeId

实现：

```rust
pub const fn type_id_of<T: 'static>() -> std::any::TypeId;
pub fn same_type<T: 'static, U: 'static>() -> bool;
```

要求：

1. `type_id_of` 必须是 **`const fn`**，能在 `const` 上下文里调用，例如：
   ```rust
   const ID: std::any::TypeId = type_id_of::<u8>();
   ```
2. `same_type::<T, U>()` 当且仅当 `T` 和 `U` 是同一个类型时返回 `true`。
3. 不能自己编一个 ID（比如用 `type_name` 字符串哈希）；必须是标准库的 `TypeId`。
4. 只能使用标准库（Rust 1.91）；不得使用 `unsafe`。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
