# 题目：有向带权图最短路

实现：

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum PathError {
    NegativeCycle,
}

pub fn shortest_path(
    n: usize,
    edges: &[(u32, u32, i64)],
    source: u32,
    target: u32,
) -> Result<Option<i64>, PathError>;
```

要求：

1. `edges` 中每条边 `(u, v, w)` 表示 `u -> v`，权重为 `w`，可能有负权边。
2. 返回 `source` 到 `target` 的最短距离；不可达返回 `Ok(None)`。
3. 如果从 `source` 可达一个负环，最短距离没有定义，返回 `Err(PathError::NegativeCycle)`；
   不可达的负环不影响结果。
4. `source` 或 `target` 越界时返回 `Ok(None)`。
5. `n` 最大 200_000，`edges` 最大 500_000；单次调用要在 1 秒内完成。
6. 不得 panic；不得使用 `unsafe` 或外部 crate；只能使用标准库（Rust 1.91）。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
