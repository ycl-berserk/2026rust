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

统一入口 `./harness/solve.sh <prompt.md> <out>` 自动生成 `<out>/src/lib.rs`。Windows 提供 `solve.ps1`。求解器使用 Rust 实现，按题面与通用 Skill 生成候选，检索本机标准库文档，并用原生 `exec` 在临时 Cargo crate 中取得编译或测试反馈。提交版 `verified` 并行获取候选和独立测试，根据诊断修复，再将自动交付的候选交给评测端。架构图、工具协议和入口见 [B 部分实验报告](harness/REPORT.md)。

### 2.2 对照与关键发现

V0 基线另按每题三次、至少两次官方 PASS 的口径重测。十道题中 **2/10** 达标，30 次作答有 10 次通过、15 次编译失败、4 次请求超时和 1 次隐藏测试失败。[严格口径逐次数据](harness/experiments/2026-12-16-v0-baseline-three-trials.json)

十道开发题的主表包含 50 次自动运行，其中 03-279 使用同口径全配置复测的五条结果。更新后 V0 和仅 Skill 均为 **4/10**，Fast、Full 和 Verified 均为 **10/10**，依次使用 24、38 和 34 次模型请求。复测前五组通过数依次为 3、5、9、9、9，原轮数据和更新过程均已归档。逐请求实报 token、覆盖率、耗时和逐题诊断见 [B 部分实验报告](harness/REPORT.md)。

答辩可用 03-332 说明编译反馈如何修复具体 Rust 错误。初稿的 `guard.downgrade()` 触发 `E0599`。Harness 应用编译器给出的关联函数调用建议并重编译，最终通过 2/2 项官方测试，未为这次本地修复发起新请求。

### 2.3 复现与答辩

主实验使用本组 10 道题，课程基线和四种 Harness 配置逐题运行。逐次状态、调用、令牌用量、源码哈希与判题诊断见 [实验记录](harness/experiments/README.md)。答辩计时与 Starter 修复复测保存在 [历史记录](harness/experiments/HISTORY.md)。助教盲测由课程方在冻结后执行。

## 3. C 部分：项目（待填）

## 4. 分工（待填）

| 成员 | 负责 |
| --- | --- |
| | |
