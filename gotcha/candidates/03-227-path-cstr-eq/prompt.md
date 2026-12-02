# 题目：1.90/1.91 新增的跨类型比较

实现：

```rust
pub fn path_equals<P>(path: P, text: &str) -> bool
where
    P: std::cmp::PartialEq<str>;

pub fn cstring_equals<C>(cstring: C, cstr: &std::ffi::CStr) -> bool
where
    C: std::cmp::PartialEq<std::ffi::CStr>;
```

要求：

1. `path_equals` 必须利用 Rust 1.91 为 `Path` / `PathBuf` 新增的
   `PartialEq<str>` 实现，直接比较，不要用 `to_str()` 或 `Path::new()` 绕过。
2. `cstring_equals` 必须利用 Rust 1.90 为 `CString` 新增的
   `PartialEq<CStr>` 实现，直接比较，不要用 `as_c_str()` 绕过。
3. 函数签名里的 trait bound 必须保持为 `PartialEq<str>` 和
   `PartialEq<CStr>`（不是 `PartialEq<&str>` / `PartialEq<&CStr>`）。
4. 不得自己 impl 标准库类型；不得使用 `unsafe`。
5. 只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名；
   不要写文档注释或示例，保持实现精简。
