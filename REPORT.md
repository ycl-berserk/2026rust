# 技术报告

> Rust 系统开发实践 · 期末大作业
> 组员与分工：待填（A：出题；B：Harness；C：项目）

## 0. 总览

| 部分 | 内容 | 状态 |
| --- | --- | --- |
| A · 出题 | 10 道题 + 隐藏测试 + 判题工具 | 题目/测试/工具完成；基线有效性未达标，已交接 |
| B · 解题 | 自动解题 Harness | 待讨论 |
| C · 项目 | 独立 workspace 项目 | 待讨论 |

## 1. A 部分：出题

### 1.1 目标

按第十一讲的标准，出 10 道“基线模型做不对”的 Rust 题。每道题必须：

1. 正解跑隐藏测试全绿；
2. 基线模型（`mimo-v2.6-pro`，`temperature = 1`，`thinking = enabled`）跑 3 次，
   至少 2 次翻车；
3. `why.md` 讲清楚 AI 错在哪一行、踩了什么 Rust 概念、正确思路。

### 1.2 当前 10 道题

| 编号 | 题目 | 概念 | 依赖的稳定版本 |
| --- | --- | --- | --- |
| 03-101 | as-chunks | 切片布局、零分配 | `as_chunks` / `as_rchunks`（1.88） |
| 03-102 | vec-extract-if | 惰性迭代器、签名漂移 | `Vec::extract_if(range, filter)`（1.87/1.91） |
| 03-103 | btreemap-extract-if | 有序集合、惰性抽取 | `BTreeMap::extract_if(range, pred)`（1.91） |
| 03-104 | file-try-lock | 文件锁、错误类型 | `File::lock/try_lock/unlock`（1.89） |
| 03-105 | io-pipe | 跨平台 IO、线程 | `io::pipe`（1.87） |
| 03-106 | cell-array | 内部可变性、零拷贝 | `Cell::as_array_of_cells`（1.91） |
| 03-107 | float-next-after | IEEE-754、位运算 | `f64::next_up` / `next_down`（1.86） |
| 03-108 | round-ties-even | 浮点舍入 | `f64::round_ties_even`（1.90） |
| 03-109 | hashmap-extract-if | 哈希集合、惰性抽取 | `HashMap::extract_if`（1.88） |
| 03-110 | disjoint-mut | 借用检查、错误类型 | `slice::get_disjoint_mut`（1.86/1.91） |

出题红线：题面不矛盾、不故意漏信息、不要求 `unsafe`、只测题面写了的、
外部 crate 锁版本（本批全部只用 std）。

### 1.3 隐藏测试的武器

1. **返回标准库新类型**：`ExtractIf`、`PipeReader/PipeWriter`、`TryLockError`、
   `GetDisjointMutError`，迫使实现使用对应 API，不能自己包一层 `impl Iterator`。
2. **零分配 / 零 unsafe 约束**：`as_chunks` 必须返回 `&[[T; N]]`，
   手动实现无法在不分配、不用 unsafe 的情况下完成。
3. **惰性语义**：`extract_if` 的“提前 drop 时保留未访问元素”用部分消费测试。
4. **边界与特殊值**：`-0.0`、`NaN`、`INFINITY`、`usize::MAX`、重复索引。
5. **精确行为**：文件锁被第二个句柄占用时返回 `WouldBlock`，而不是阻塞或忽略。

### 1.4 离线验证

- 正解：10/10 `PASS`（`judge_all.ps1`）。
- 反向验证：为每道题手写“典型 AI 坏实现”，`judge` 全部被抓：
  - `COMPILE_ERROR`：旧签名 `extract_if(filter)`、缺 `TryLockError` 分支、
    返回 `Option` 而不是 `Result`、缺 `&` 组合等；
  - `TEST_FAIL`：余数顺序错、惰性语义错、`-0.0`/`NaN` 处理错、
    `round()` 代替 `round_ties_even`、越界未拒绝等。
- 这一步证明隐藏测试不是“正解能过、错解也能过”。

### 1.5 基线实测与结论

官方口径（PPT）：`mimo-v2.6-pro`、`temperature = 1`、`thinking = enabled`，
统一用 `final/rbench` 的 `baseline`；**PPT 没有规定 `max_tokens`**。

实际测试（本地网关，32768 输出预算）：

- 模型自报知识截止 **2025-06-30**（不是官方文档写的 2024-12）；
- 10 道新题的正解全部 PASS，基线也大多一次通过；
- `03-102` 出现过一次“用 1.87 旧 `extract_if` 签名”的 `COMPILE_ERROR`，
  但再跑 3 次又 3/3 全过；
- 因此 **A 的“3 次至少 2 次翻车”没有稳定达标**。

结论：题目和测试是有效的（能抓住目标错误），但当前模型比作业假设的强很多。
下一步要么按官方 `final/rbench` 的 `max_tokens` 重跑，要么继续加难
（组合多个 1.89–1.91 API、或换更大的解析器/解释器题）。

### 1.6 AI 错因分析

每道题的详细分析见 `gotcha/tasks/03-xxx/why.md`。共性可以归为四类：

1. **版本漂移**：模型知道旧 API，不知道 1.91 的签名变化
   （`Vec::extract_if` 从 `(filter)` 变成 `(range, filter)`，filter 收 `&mut T`）。
2. **新返回类型**：`TryLockError`、`GetDisjointMutError`、`ExtractIf` 等
   不能靠 `io::Error` / `Option` / `impl Iterator` 混过去。
3. **“看起来能替代”的写法**：用 `retain` 代替惰性 `extract_if`、
   用 `round()` 代替 `round_ties_even`、用 `chunks_exact` 代替 `as_chunks`，
   行为在边界上不对。
4. **特殊值**：`-0.0`、`NaN`、`INFINITY`、`usize::MAX`、重复索引。

### 1.7 备选题

`gotcha/archive/` 保留了 11 道更早的候选，可作为替换：

- `03-011-json-parser`：完整递归下降 + 精确字节错误偏移；
- `03-006-stable-partition-no-alloc`：稳定原地划分 + 稳定排序、零分配；
- `03-004-reentrant-registry`：`Send + Sync` + 锁外回调 + 重入；
- `03-005-grapheme-prefix`：CRLF / 组合符 / ZWJ / 区域指示符；
- `03-002-money-display-flags`：`Formatter` flag + 千分位 + 符号零填充；
- 其余见 `gotcha/archive/`。

### 1.8 交接

- 先看 `HANDOFF.md`；
- 用官方 `final/rbench` 确认 `max_tokens` / 模型版本；
- 对 3/3 全过的题，从 archive 换题或组合多个新 API；
- 每题先 `judge` 正解全绿，再 `baseline --runs 3`；
- `why.md` 的“基线实测”按最终 3 次结果补。

## 2. B 部分：Harness（待填）

## 3. C 部分：项目（待填）

## 4. 分工（待填）

| 成员 | 负责 |
| --- | --- |
| | |
