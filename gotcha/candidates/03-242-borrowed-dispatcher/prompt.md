# 题目：可以借用局部变量的 Dispatcher

实现：

```rust
pub struct Dispatcher;

impl Dispatcher {
    pub fn new() -> Self;
    pub fn add(&mut self, handler: impl Fn(&str) -> String);
    pub fn dispatch(&self, input: &str) -> Vec<String>;
}
```

要求：

1. `add` 注册一个 handler；`dispatch` 按注册顺序调用所有 handler，返回结果。
2. handler 可以借用调用方的局部变量，只要 `Dispatcher` 还在使用，这些局部变量就仍然有效。
3. 不要求 handler 是 `'static`，也不要把 handler 复制成独立的数据。
4. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
