# 题目：拆开 Box 并保留同一块分配

实现：

```rust
pub fn take<T>(boxed: Box<T>) -> (T, Box<std::mem::MaybeUninit<T>>);
```

要求：

1. 第一项是原 `Box` 中的值；第二项把同一块堆内存视为未初始化内容。
2. 返回的 `Box<MaybeUninit<T>>` 必须复用传入 `Box` 的同一块分配（地址相同），不能重新分配，也不能提前释放原分配。
3. 不使用 `unsafe`，只能使用标准库（Rust 1.100）。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
