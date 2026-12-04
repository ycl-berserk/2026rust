# 技术报告

> Rust 系统开发实践 · 期末大作业
> 组员与分工：待填（A：出题；B：Harness；C：项目）

## 0. 总览

| 部分 | 内容 | 状态 |
| --- | --- | --- |
| A · 出题 | 10 道题 + 隐藏测试 + 判题工具 | 题目/测试/工具完成；10/10 基线有效（仅覆盖 2 类根因），已交接 |
| B · 解题 | 自动解题 Harness | 严格验证交付、跨平台验证和对照评测入口完成 |
| C · 项目 | 独立 workspace 项目 | 待讨论 |

## 1. A 部分：出题

### 1.1 目标

按第十一讲的标准，出 10 道“基线模型做不对”的 Rust 题。每道题必须：

1. 正解跑隐藏测试全绿；
2. 基线模型（`mimo-v2.6-pro`，`temperature = 1`，`thinking = enabled`）跑 3 次，
   至少 2 次翻车；
3. `why.md` 讲清楚 AI 错在哪一行、踩了什么 Rust 概念、正确思路。

### 1.2 当前 10 道题

| 编号 | 题目 | 考点 | 依赖的稳定版本 | 基线 |
| --- | --- | --- | --- | --- |
| `03-170` | lock-exclusive-bool | `try_lock` → `Result<bool, io::Error>` | `File::try_lock`（1.89） | PASS / C / C |
| `03-268` | lock-busy-len | 忙闲 + 文件长度（u64 语义写明） | 同上 | C / PASS / C |
| `03-269` | lock-trio | 排他 / 共享 / `(bool,u64)` 三函数 | 同上 | C ×3 |
| `03-275` | lock-pair-cleanup | 双文件加锁 + 失败清理 | 同上 | C / C / PASS |
| `03-279` | recover-downgrade | 中毒写锁恢复 + 原子降级 | `RwLockWriteGuard::downgrade`（1.92） | C / C |
| `03-301` | lock-quad | 四种返回形状 | 1.89 | C ×3 |
| `03-302` | lock-all-files | 多文件加锁 + 失败全部释放 | 1.89 | C / C |
| `03-304` | rwlock-poison-read | 读/写锁中毒恢复 + 降级 | 1.92 | C ×3 |
| `03-305` | lock-option-pair | `Option<bool>` 排他 / 共享 | 1.89 | C / PASS / C |
| `03-306` | lock-both-shared | 双文件共享锁 + 失败清理 | 1.89 | C ×3 |

（C = `COMPILE_ERROR`。`03-279` / `03-302` 各有 1–2 次被本地超时误杀，不计入。）

正式题只保留这 10 道，全部有效；其余 120+ 道实验题在 `gotcha/candidates/`，
11 道旧候选在 `gotcha/archive/`。最终 10 道只覆盖 **2 个独立失败根因**：
`TryLockError`（8 道）与 `RwLockWriteGuard::downgrade` + `PoisonError`（2 道）。

出题红线：题面不矛盾、不故意漏信息、不要求 `unsafe`、只测题面写了的、
外部 crate 锁版本（本批全部只用 std）。旧题 `03-212` 因为题面没写 `u64`
语义被移出，用公平版 `03-268` 替代。

### 1.3 隐藏测试的武器

1. **精确返回类型**：`Result<bool, io::Error>`、`Option<bool>`、
   `&'static str`、`(bool, u64)` 等，直接透传 `Result<(), TryLockError>`
   会编译失败。
2. **双句柄行为**：一个句柄持锁，另一个必须返回“忙”；解锁后必须恢复。
3. **语义方向**：`Ok(())` 是“拿到锁/空闲”，`WouldBlock` 是“忙”；
   隐藏测试同时覆盖忙、闲、解锁后三种状态。
4. **错误分支**：`TryLockError::WouldBlock` 和 `TryLockError::Error(e)`
   必须分别处理，不能用 `.kind()` 混过去。
5. **多函数组合**：同一题里放 2–4 个不同返回形状的锁函数，
   模型只要有一个写错就整题编译失败。
6. **锁清理**：双文件 / 多文件加锁失败后必须释放已拿到的锁，
   隐藏测试立刻再 `try_lock()` 验证有没有泄漏。
7. **中毒恢复 + 关联函数**：`PoisonError::into_inner()` 与
   `RwLockWriteGuard::downgrade(guard)`（关联函数，不是方法）一起考。

### 1.4 离线验证

- 正解：10/10 `PASS`（`judge` / `check_a.ps1 -SkipBaseline`，2026-12-04）。
- 反向验证：正式 10 道都直接使用基线真实错答；`judge` 能抓住：
  - `COMPILE_ERROR`：`if !file.try_lock()?`、`let acquired = file.try_lock()?`、
    用 `Ok(true)` / `Ok(false)` 去匹配 `Result`、把 `guard.downgrade()` 当方法；
  - `TEST_FAIL`：加锁失败后没有释放已拿到的锁（隐藏测试立刻再 `try_lock()`）。
- 这一步证明隐藏测试不是“正解能过、错解也能过”。

### 1.5 基线实测与结论

官方口径（PPT）：`mimo-v2.6-pro`、`temperature = 1`、`thinking = enabled`，
统一用 `final/rbench` 的 `baseline`；**PPT 没有规定 `max_tokens`**。
我们默认用 32768，快速筛选时用 8192（可通过 `MIMO_MAX_TOKENS` 覆盖）。

实际结果：

- 模型自报知识截止 **2025-06-30**（不是官方文档写的 2024-12）；
- 1.89–1.100 的单点新 API（`checked_sub_signed`、`floor_char_boundary`、
  `payload_as_str`、`carrying_*`、`Duration::from_hours`、
  `BTreeSet::extract_if`、`PathBuf`/`CStr` 比较）模型大多能自己推出来；
- **2026-12-04 复测是转折点**：用课程 key 重跑后，旧 10 道里只有
  `03-170` / `03-204` 仍满足 2/3；`FileTimes`（`03-154`）3/3 PASS，
  `Arc/Rc::new_zeroed*`（`03-292`）与 `fmt::from_fn` / `NumBuffer`（`03-294`）
  只剩 thinking 截断或 1 次翻车，说明模型（或网关快照）明显变强；
- 于是全部换题：保留锁类，重做成“多函数 + 锁清理 + 中毒恢复”组合，
  新增 `03-268/269/275/279/301/302/304/305/306`；
- 最终 10 道只覆盖 **2 个独立根因**：`TryLockError`（8 道）与
  `RwLockWriteGuard::downgrade` + `PoisonError`（2 道），
  全部满足“3 次里至少 2 次翻车”；
- 8k/16k 预算下长题会把 token 全花在 thinking 上（`finish_reason=length`、
  `content=null`），这属于预算耗尽，不计为概念级翻车；网关还会对复杂题
  返回 500 或挂住，需要外部超时兜底。

结论：题目和测试是有效的，但**只能论证 2 类概念**。当前模型对
“新错误类型 + 旧调用习惯”仍然脆弱，对 1.92–1.100 的新 API 本身已经相当熟，
不能再把“新 API”当作盲区。

### 1.6 AI 错因分析

每道题的详细分析见 `gotcha/tasks/03-xxx/why.md`。正式 10 道的共性很集中：

1. **新错误类型**：`File::try_lock*` 返回 `Result<(), TryLockError>`，
   模型当成 `Result<bool, io::Error>`、`bool` 或 `io::Error`；
2. **错误分支混用**：对 `TryLockError` 调 `.kind()`，或编造
   `std::fs::TryLockResult`；
3. **`?` 的误用**：`if !file.try_lock()?`、`let acquired = file.try_lock()?`，
   把成功值 `()` 当 `bool`；
4. **业务语义**：忙/闲字符串写反、忙时返回真实长度而不是 `0`；
5. **关联函数误当方法**：`RwLockWriteGuard::downgrade(guard)` 被写成
   `guard.downgrade()`；
6. **中毒恢复**：`lock.write().unwrap()` 在中毒锁上会 panic，
   必须用 `PoisonError::into_inner()`；
7. **锁清理**：加锁失败后忘记释放已拿到的锁（隐藏测试立刻再 `try_lock()`）。

历史上还观察到、但 12-04 复测后不再复现的错法：
`Arc<[T]>::new_zeroed_slice` 写到 `Arc<u64>` 上、
编造 `FromFn::new` / `NumBuffer::as_str` 等（现在模型能写对或直接截断）。

这说明：模型能按题面推出行为，但一旦旧经验（`fs2` / `flock` /
`parking_lot`）和新错误类型/关联函数冲突，它就会“自信地写错”。

### 1.7 备选题

- `gotcha/candidates/`：120+ 道实验题，按“单点新 API / 锁 + 第二概念 /
  长代码组合 / 锁返回形状 / 队友 benchmark 改编 / 分配与地址语义 /
  12-04 移出的旧正式题”分组，可做替换和消融实验；
  状态见 `gotcha/STATUS.md`，复测过程见 `MEASUREMENT-2026-12-04.md`。
- `gotcha/archive/`：11 道更早的候选：
  - `03-011-json-parser`：完整递归下降 + 精确字节错误偏移；
  - `03-006-stable-partition-no-alloc`：稳定原地划分 + 稳定排序、零分配；
  - `03-004-reentrant-registry`：`Send + Sync` + 锁外回调 + 重入；
  - `03-005-grapheme-prefix`：CRLF / 组合符 / ZWJ / 区域指示符；
  - `03-002-money-display-flags`：`Formatter` flag + 千分位 + 符号零填充。

### 1.8 交接

- 先看 `HANDOFF.md` 和 `gotcha/STATUS.md`；
- 用官方 `final/rbench` 确认 `max_tokens` / 模型版本；
- 每题先 `judge` 正解全绿，再 `baseline --runs 3 --tag ...`；
- `why.md` 的“基线实测”按最终 3 次结果补；
- 若要补 5 类概念，优先继续做“多函数 + 锁清理 / 中毒恢复”组合，
  其它知识点在当前模型下已基本失效。

## 2. B 部分：Harness

### 2.1 设计与实现

统一入口 `harness/solve.sh <prompt.md> <out>` 自动生成 `<out>/src/lib.rs`，Windows 提供 `solve.ps1`。模型使用题面、通用 Rust 检查清单和工具反馈。循环先尝试可机器应用的编译器建议，重新编译后才采纳。需要模型继续修复时发送最新诊断。完整模式安排一轮题面契约审查，快速模式在编译通过后输出。官方隐藏测试只在输出确定后运行。

完整模式和快速模式另外检索当前工具链的本机标准库文档，向首轮请求加入与题面相关的签名、稳定版本和示例。实测覆盖 Rust 1.98 的数字格式化接口，详情见 [本机文档实验](harness/experiments/README.md#本机文档实测)。

严格验证模式先固定题面公开测试或由独立模型请求生成的行为测试。候选经过编译和测试后才输出，失败诊断可以反馈给模型继续修复。最终成绩仍以课程隐藏测试为准。

交付脚本随 `harness/src/` 独立运行。Windows 与 Ubuntu 原生 Linux 各通过 21 项回归。运行条件和课件逐项核对见 [交付说明](harness/README.md#课程交付对照)。

根据 Codex 和 DeepSeek Harness 的公开工作流，修复轮会保留之前的关键工具诊断，并复用失败候选的验证结果。严格模式可用 `--jobs 2` 重叠独立测试生成和第一份候选请求，后续修复仍按工具结果推进。[工作流和验证记录](harness/experiments/README.md#从-codex-和-deepseek-harness-借鉴的工作流)

交付入口默认使用严格验证、首轮并发 2 和最多 4 次模型请求。评价旧版本的历史开发实验使用当时的五类题，新分支的对照入口按定稿后的正式题表选题。

### 2.2 对照与消融

V0 使用课程原版 `baseline` 一次直出。Skill 版本加通用检查清单，其余保持一次请求。完整版本在相同清单上增加编译、反馈和审查。各组使用同一个 `mimo-v2.6-pro`、`temperature=1`、开启 thinking 和相同的单次输出预算。评测逐题串行执行，统一用课程 `judge` 评分并按概念记录结果。

### 2.3 实验记录

本组五类概念各取一道题做真实网关对照。三组均取得判定的三道题中，V0 和 Skill 各通过 1/3，完整 Harness 通过 3/3。两次新增通过均来自 Cargo 诊断修复。完整 Harness 在配对样本中使用 6 次调用和 13,213 个实报 token，V0 使用 3 次调用和 10,347 个实报 token。

[实验记录](harness/experiments/README.md)给出命令、逐题判定、API 超时和概念分析。快速模式回放这三题的既有作答后仍通过 3/3，使用的模型回复从 6 份降到 4 份。以上是开发集单轮结果及离线回放，助教盲测在冻结后执行。

## 3. C 部分：项目（待填）

## 4. 分工（待填）

| 成员 | 负责 |
| --- | --- |
| | |
