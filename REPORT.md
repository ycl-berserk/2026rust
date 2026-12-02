# 技术报告

> Rust 系统开发实践 · 期末大作业
> 组员与分工：待填（A：出题；B：Harness；C：项目）

## 0. 总览

| 部分 | 内容 | 状态 |
| --- | --- | --- |
| A · 出题 | 10 道题 + 隐藏测试 + 判题工具 | 题目/测试/工具完成；2/10 基线有效，已交接 |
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

| 编号 | 题目 | 概念 | 依赖的稳定版本 | 基线 |
| --- | --- | --- | --- | --- |
| 03-101 | as-chunks | 切片布局、零分配 | `as_chunks` / `as_rchunks`（1.88） | 1/1 PASS |
| 03-102 | vec-extract-if | 惰性迭代器、签名漂移 | `Vec::extract_if(range, filter)`（1.87/1.91） | 3/3 PASS |
| 03-103 | btreemap-extract-if | 有序集合、惰性抽取 | `BTreeMap::extract_if(range, pred)`（1.91） | 1/1 PASS |
| 03-105 | io-pipe | 跨平台 IO、线程 | `io::pipe`（1.87） | 1/1 PASS |
| 03-106 | cell-array | 内部可变性、零拷贝 | `Cell::as_array_of_cells`（1.91） | 1/1 PASS |
| 03-107 | float-next-after | IEEE-754、位运算 | `f64::next_up` / `next_down`（1.86） | 1/1 PASS |
| 03-109 | hashmap-extract-if | 哈希集合、惰性抽取 | `HashMap::extract_if`（1.88） | 1/1 PASS |
| 03-110 | disjoint-mut | 借用检查、错误类型 | `slice::get_disjoint_mut`（1.86/1.91） | 1/1 PASS |
| **03-112** | sys-bundle | 文件锁 + pipe + Cell | `File::try_lock*`、`io::pipe`、`as_array_of_cells` | **2/2 COMPILE_ERROR（有效）** |
| **03-122** | lock-shared | 共享锁 / 排他锁 | `File::try_lock_shared` / `try_lock`（1.89） | **2/3 COMPILE_ERROR（有效）** |

基线列只写已经跑出来的样本；未跑满 3 次的题标“未达标”，不冒充有效题。
正式题只保留这 10 道，其余 37 道实验题在 `gotcha/candidates/`，11 道旧候选在
`gotcha/archive/`。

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

- 正解：10/10 `PASS`（`judge` / `check_a.ps1 -SkipBaseline`）。
- 反向验证：前 8 道手写“典型 AI 坏实现”，`03-112` / `03-122` 直接使用基线真实错答，
  `judge` 全部能抓住：
  - `COMPILE_ERROR`：旧签名 `extract_if(filter)`、缺 `TryLockError` 分支、
    返回 `Option` 而不是 `Result`、缺 `&` 组合等；
  - `TEST_FAIL`：余数顺序错、惰性语义错、`-0.0`/`NaN` 处理错、
    越界未拒绝等。
- 这一步证明隐藏测试不是“正解能过、错解也能过”。

### 1.5 基线实测与结论

官方口径（PPT）：`mimo-v2.6-pro`、`temperature = 1`、`thinking = enabled`，
统一用 `final/rbench` 的 `baseline`；**PPT 没有规定 `max_tokens`**。
我们默认用 32768，快速筛选时用 8192（可通过 `MIMO_MAX_TOKENS` 覆盖）。

实际结果：

- 模型自报知识截止 **2025-06-30**（不是官方文档写的 2024-12）；
- 正式 10 道题正解全部 PASS，但基线大多数一次就过；
- **`03-112`**：2 次独立样本都是 `COMPILE_ERROR`，同一处 `file.try_lock()` 类型错；
- **`03-122`**：前 3 个样本里 2 次 `COMPILE_ERROR`（p1 32k 错、f1 PASS、f2 8k 错），
  满足 2/3；
- 其余 8 道：1 次或 3 次 PASS，未达标；
- 长组合题在 8k 预算下会把 token 全花在 thinking 上（`finish_reason=length`、
  `content=null`），这属于预算耗尽，不计为概念级翻车。

结论：题目和测试是有效的（能抓住目标错误），但当前模型比作业假设的强很多。
唯一稳定点是 **1.89 的 `File::try_lock*` 返回 `TryLockError`，模型仍按旧的
`bool` / `io::Error` 习惯写**。下一步要么按官方 `final/rbench` 的 `max_tokens`
重跑，要么继续围绕 1.89–1.91 的新错误类型做单点/组合题。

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

- `gotcha/candidates/`：37 道实验题，按“单点新 API / 锁 + 第二概念 /
  长代码组合”分组，可做替换和消融实验；状态见 `gotcha/STATUS.md`。
- `gotcha/archive/`：11 道更早的候选：
  - `03-011-json-parser`：完整递归下降 + 精确字节错误偏移；
  - `03-006-stable-partition-no-alloc`：稳定原地划分 + 稳定排序、零分配；
  - `03-004-reentrant-registry`：`Send + Sync` + 锁外回调 + 重入；
  - `03-005-grapheme-prefix`：CRLF / 组合符 / ZWJ / 区域指示符；
  - `03-002-money-display-flags`：`Formatter` flag + 千分位 + 符号零填充。

### 1.8 交接

- 先看 `HANDOFF.md` 和 `gotcha/STATUS.md`；
- 用官方 `final/rbench` 确认 `max_tokens` / 模型版本；
- 对 3/3 全过的题，从 `gotcha/candidates/` / `gotcha/archive/` 换题，
  或组合多个 1.89–1.91 新 API；
- 每题先 `judge` 正解全绿，再 `baseline --runs 3 --tag ...`；
- `why.md` 的“基线实测”按最终 3 次结果补。

## 2. B 部分：Harness（待填）

## 3. C 部分：项目（待填）

## 4. 分工（待填）

| 成员 | 负责 |
| --- | --- |
| | |
