# 题目：只修改访问时间

实现：

```rust
pub fn touch_accessed(
    path: &std::path::Path,
    accessed: std::time::SystemTime,
) -> std::io::Result<()>;
```

要求：

1. 只把文件的**访问时间**设置为 `accessed`。
2. 文件的**修改时间必须保持调用前的值不变**，不能顺手改成当前时间。
3. 其它元数据（长度、权限等）不变。
4. 不使用 `unsafe`，只能使用标准库（Rust 1.91）。
5. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
