# 公开 benchmark 参考（2026-12）

> 目的：看“最新/最难”的公开 benchmark 在考什么，避免只在自己的题里打转。

## 1. SWE-bench Multilingual

- 300 道真实 GitHub issue/PR，42 个仓库，9 门语言；
- Rust 仓库包括 tokio、axum、nushell、ripgrep、bat、ruff、uutils/coreutils；
- 官方 baseline（Claude 3.7 Sonnet + SWE-agent）总体 42.7%；
- **Rust 58.1% 解决率，是 9 门语言里最高的**；C/C++ 28.6%、Go 31.0%、JS/TS 34.9%；
- 中位 gold patch 只有 **10 行**，95 分位 110 行。

对我们的启发：

- “普通 Rust 工程题”对强模型并不难，Rust 甚至比 C/C++/Go 更容易；
- 真正难的是**局部 API/类型契约**、跨文件一致性、精确错误语义；
- 这和我们实测一致：新 API 单点大多 PASS，`TryLockError` / `FileTimes` 才稳定翻车。

## 2. GSO（Challenging Software Optimization Tasks）

- 102 个性能优化任务，10 个代码库，5 门语言；
- 给 agent 一个 codebase + performance test 作为精确规格；
- 指标：`Opt@1` / `Opt@K`，要求达到人类专家优化的 ≥95% 加速，同时 correctness tests 全过；
- 有 **Hack Detector**，惩罚 memoization、改 harness、作弊式优化。

对我们的启发：

- 可以做“性能/零分配/复杂度”题，但隐藏测试要同时测正确性和分配/计时；
- 计时类测试在网关上容易抖动，适合用**分配计数、比较次数、size_hint** 这类确定性指标，而不是墙钟时间；
- 我们试过 `03-006` / `03-230` 稳定划分零分配，模型在 16k 能写对，说明单纯“零分配”不够。

## 3. ProgramBench（2026-05）

- 从零构建“有意义的软件 artifact”，不是单函数题；
- 更接近 B/C 的工程题，而不是 A 的单 `lib.rs`。

对我们的启发：

- A 的格式限制在 `lib.rs + hidden tests`，不适合直接照搬；
- 但可以借鉴“从零实现一个小系统”的 scoring：输入/输出协议、错误处理、边界、持久化。

## 4. CodeClash（2025-11）

- 评估模型作为“目标导向开发者”，不是单 task；
- 更接近多轮 agent 项目，不是 A 的单文件题。

## 5. LiveCodeBench

- 持续收集 LeetCode/AtCoder/Codeforces 新题，按发布时间做 contamination-free 评估；
- 强模型在 Hard 档仍然明显掉分，但主要是算法/构造，不是 Rust 类型系统。

对我们的启发：

- 算法难题（如 `03-153` 区间加/区间最小值）有价值，但模型在 16k 能写对；
- 如果要做，应该选**反例多、边界多、需要严格证明**的算法，而不是模板题。

## 6. 结论

公开 benchmark 和我们的实验指向同一件事：

1. **Rust 语法/常规工程不是主要难点**；
2. 稳定翻车点在**新 API/新错误类型/精确契约**；
3. 性能题要用确定性指标，避免墙钟时间；
4. 单文件 A 题最适合做“签名/类型/错误语义”陷阱，不适合做大型工程题。
