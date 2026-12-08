# 技术报告

> Rust 系统开发实践 · 期末大作业
> 组员与分工：待填（A：出题；B：Harness；C：项目）

## 0. 总览

| 部分 | 内容 | 状态 |
| --- | --- | --- |
| A · 出题 | 10 道题 + 隐藏测试 + 判题工具 | 题目/测试/工具完成；10/10 基线有效（覆盖 6 类知识点），已交接 |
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

| 编号 | 题目 | 考点 | 依赖的稳定版本 | 基线（128k / 20min） |
| --- | --- | --- | --- | --- |
| `03-008` | vec2-operator-matrix | 运算符 trait 矩阵 | `std::iter::Sum` | C / C |
| `03-269` | lock-trio | `TryLockError` 三函数 | `File::try_lock*`（1.89） | P / C / C |
| `03-279` | recover-downgrade | 中毒恢复 + 原子降级 | `RwLockWriteGuard::downgrade`（1.92） | C / C / C |
| `03-306` | lock-both-shared | 共享锁 + 失败清理 | 1.89 | P / C / C |
| `03-330` | downgrade-and-pipe | 降级 + 匿名管道 | 1.87 / 1.92 | C / P / C |
| `03-332` | downgrade-and-wake | 降级 + `Wake` | 1.92 | C / C / P |
| `03-335` | lock-trio-and-share-mode | 锁 trio + 独占共享模式 | 1.89 / Windows | C / C / C |
| `03-346` | lock-trio-and-countdown | 锁 trio + 迭代器 trait 矩阵 | 1.89 | C / C / P |
| `03-337` | shared-cleanup-and-interval | 共享锁清理 + `TryFrom` | 1.89 | C / P / C |
| `03-338` | shared-cleanup-and-countdown | 共享锁清理 + 迭代器 trait | 1.89 | C / C / P |

（C = `COMPILE_ERROR`，P = `PASS`；被本地超时误杀或网关 `API_ERROR` 的运行不计入。）

正式题只保留这 10 道，全部有效；其余 140+ 道实验题在 `gotcha/candidates/`，
10 道旧候选在 `gotcha/archive/`。最终 10 道覆盖 **8 类知识点**，
且**全部是真实编译错误或测试失败**，不依赖 TIMEOUT。

出题红线：题面不矛盾、不故意漏信息、不要求 `unsafe`、只测题面写了的、
外部 crate 锁版本（本批全部只用 std）。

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
8. **运算符 trait 矩阵**：四种所有权组合、`Sum`/`Neg`/`Assign` 全部覆盖，
   少一个 impl 就编译失败。
9. **分配地址检查**：`Box::take` 返回的 `Box<MaybeUninit<T>>` 必须与原
   `Box` 地址相同。
10. **新 API 回退语义**：`Peekable::next_if_map` 的 `Err(item)` 必须把元素
    放回；`NumBuffer::format_into` 必须零堆分配。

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
2026-12-05 起 `rbench` 默认**不传** `max_tokens`，单请求超过 300 秒记为
`TIMEOUT`（规则允许，计入翻车）。

实际结果：

- 模型自报知识截止 **2025-06-30**（不是官方文档写的 2024-12）；
- 1.89–1.100 的单点新 API（`checked_sub_signed`、`floor_char_boundary`、
  `payload_as_str`、`carrying_*`、`Duration::from_hours`、
  `BTreeSet::extract_if`、`PathBuf`/`CStr` 比较）模型大多能自己推出来；
- 12-04 用课程 key 复测后，旧 10 道大多不再翻车（`FileTimes` 3/3 PASS、
  `Arc/Rc::new_zeroed*` 截断、`fmt::from_fn` 截断）；
- 12-05 去掉 `max_tokens` 后，`03-248` 最短路从“8k/16k/32k 全部 length”
  变成 **PASS（573 秒）**，说明预算确实压掉了一些本来能解的题；
  但 `03-254/255/283` 在无上限下仍然 10 分钟不返回；
- 最终 10 道覆盖 **6 类知识点**：`TryLockError`（4）、RwLock 降级/中毒（2）、
  运算符 trait 矩阵（1）、`Box::take`（1）、`Peekable::next_if_map`（1）、
  `NumBuffer` 零分配格式化（1），全部满足“3 次里至少 2 次翻车”；
- `03-254/255/283` 的翻车是 **TIMEOUT**（300 秒无响应），不是 token 截断；
  网关还会对复杂题返回 500 或断连，这类 `API_ERROR` 不计入。

结论：题目和测试是有效的；当前模型对“新错误类型 + 旧调用习惯”仍然脆弱，
对不熟悉的 1.9x 新 API 会长时间 thinking 直到超时，但对“新 API 本身”已经相当熟。

### 1.6 AI 错因分析

每道题的详细分析见 `gotcha/tasks/03-xxx/why.md`。最终 10 道的失败方式：

1. **新错误类型**：`File::try_lock*` 返回 `Result<(), TryLockError>`，
   模型写成 `if file.try_lock()?`，或用 `Ok(true)/Ok(false)` 匹配 `Result`；
2. **关联函数误当方法**：`RwLockWriteGuard::downgrade(guard)` 被写成
   `guard.downgrade()`；中毒锁还要 `PoisonError::into_inner()`；
3. **trait 路径错**：`Sum` 从 `std::ops` 导入（正确是 `std::iter`），
   或漏掉某个运算符 impl；
4. **分配复用**：`Box::take` 要求返回同一块分配；模型可能 panic，
   也可能长时间 thinking；
5. **回退语义**：`Peekable::next_if_map` 的 `Err(item)` 必须把元素放回；
6. **零分配格式化**：`NumBuffer::format_into` 不分配堆内存；
7. **长思考超时**：`03-254/255/283` 在 300 秒内没有返回，记为 TIMEOUT。

这说明：模型能按题面推出行为，但一旦旧经验（`fs2` / `flock` /
`parking_lot`）和新错误类型/关联函数冲突，它就会“自信地写错”；
对不熟悉的新 API，则会陷入长时间 thinking。

### 1.7 备选题

- `gotcha/candidates/`：120+ 道实验题，按“单点新 API / 锁 + 第二概念 /
  长代码组合 / 锁返回形状 / 队友 benchmark 改编 / 分配与地址语义 /
  12-04 移出的旧正式题”分组，可做替换和消融实验；
  状态见 `gotcha/STATUS.md`，复测过程见 `MEASUREMENT-2026-12-04.md`。
- `gotcha/archive/`：10 道更早的候选：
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

严格验证模式优先使用题面公开测试，也可通过独立模型请求生成行为测试。连续两次生成的测试均不可用时，交付通过 Cargo 编译检查的候选，并记录仅完成编译检查。题面测试和有效行为测试的失败诊断会反馈给模型继续修复。最终成绩以课程隐藏测试为准。

B 部分按独立 Rust Cargo 项目交付。`harness/Cargo.toml` 定义 `solve` 和 `evaluate` 两个 Rust 二进制，启动脚本负责传参。`cargo test --locked --manifest-path harness/Cargo.toml` 执行原生回归。[交付说明](harness/README.md#课程交付对照)

模型可通过原生 `exec` 在临时 Cargo 项目里调用编译检查或可用的行为测试。同一对话按助手消息原样回传 MiMo 的 `reasoning_content`，并跟踪网关实报的缓存 token 数。严格模式可用 `--jobs 2` 重叠独立测试生成和第一份候选请求。代码生成使用整题剩余时间，HTTP 5xx 或连接中断时可在预算内重发一次。[工作流和验证记录](harness/experiments/README.md#从-codex-和-deepseek-harness-借鉴的工作流)

交付入口默认使用严格验证、首轮并发 2 和每题最多 12 次模型请求。评价旧版本的历史开发实验使用当时的五类题，新分支的对照入口按定稿后的正式题表选题。

### 2.2 对照与消融

V0 使用课程原版 `baseline` 一次直出。Skill 版本加通用检查清单，其余保持一次请求。完整版本在相同清单上增加编译、反馈和审查。各组使用同一个 `mimo-v2.6-pro`、`temperature=1`、开启 thinking 和相同的单次输出预算。评测逐题串行执行，统一用课程 `judge` 评分并按概念记录结果。

### 2.3 实验记录

换题后的 `2afca50` 题单全量实测为 9/10。唯一未交付的 03-008 在生成断言复核改进后单独复跑，通过全部官方隐藏测试，含判题用时 121.41 秒。[新题单与复跑记录](harness/experiments/README.md#2026-12-08-正选题复测与断言修复)

六次请求额度版本在课程网关逐题复测 `bcbfc10` 的 10 道正选题，全部在 300 秒内通过官方隐藏测试。平均 85.86 秒，最长 255.36 秒，合计 40 次模型请求。[五分钟复测](harness/experiments/README.md#2026-12-07-正选题五分钟复测)

Rust Cargo 交付版在 Windows 通过 8 项 Rust 原生测试与 Clippy 严格检查。使用课程网关单轮复测 `03-268`，含官方判题共 100.27 秒，判定 `PASS`。[交付版实测](harness/experiments/README.md#2026-12-07-rust-交付版)

开发阶段曾按五类概念各取一道题做真实网关对照。三组均取得判定的三道题中，V0 和 Skill 各通过 1/3，完整 Harness 通过 3/3。两次新增通过均来自 Cargo 诊断修复。完整 Harness 在配对样本中使用 6 次调用和 13,213 个实报 token，V0 使用 3 次调用和 10,347 个实报 token。这组数据来自迁移前的开发实现。

[实验记录](harness/experiments/README.md)给出命令、逐题判定、API 超时和概念分析。快速模式回放这三题的既有作答后仍通过 3/3，使用的模型回复从 6 份降到 4 份。以上是开发集单轮结果及离线回放，助教盲测在冻结后执行。

## 3. C 部分：项目（待填）

## 4. 分工（待填）

| 成员 | 负责 |
| --- | --- |
| | |
