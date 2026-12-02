# 题目：捕获 panic 的字符串 payload

实现：

```rust
pub fn panic_message<F>(f: F) -> Option<String>
where
    F: FnOnce() + std::panic::UnwindSafe;
```

要求：

1. 执行 `f`：
   - 没有 panic → 返回 `None`；
   - 发生 panic → 返回 panic payload 的字符串内容；
   - payload 不是字符串（例如 `panic_any(123)`）→ 返回 `None`。
2. 必须同时识别 `panic!("...")` 产生的 `&'static str` payload 和
   `panic_any(String)` 产生的 `String` payload。
3. 捕获后要恢复原来的 panic hook，不能影响后续测试。
4. 不得使用 `unsafe`；只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
