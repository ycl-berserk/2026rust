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

## 2. B 部分：解题 Harness

### 2.1 入口和模块

课程入口为 `harness/solve.sh <prompt.md> <out>`，Windows 使用 `solve.ps1`。脚本将题面路径、输出路径和预算交给 Rust 二进制 `solve`。一次求解拥有自己的临时 Cargo crate，输出为 `<out>/src/lib.rs`、`run.json` 和可用的诊断文件。批量实验由 `evaluate` 驱动，同一题的官方隐藏测试由课程 `judge` 在交付后运行。

| 模块 | 职责 |
| --- | --- |
| [lib.rs](harness/src/lib.rs) | 维护任务截止时间和请求额度，协调候选、编译反馈、独立测试和交付。 |
| [rust_skill.txt](harness/src/rust_skill.txt) 与 [rustdocs.rs](harness/src/rustdocs.rs) | 把 Rust 约束写进检查清单，检索题面所用 API 的本机文档。 |
| [model.rs](harness/src/model.rs) | 解析流式模型回答的代码、工具调用和用量，维护模型与工具的往返消息。 |
| [exec.rs](harness/src/exec.rs) 与 [check.rs](harness/src/check.rs) | 执行受限 Cargo 操作，校验工具参数，应用可验证的编译修复。 |
| [verification.rs](harness/src/verification.rs) | 构建并执行行为测试，区分候选错误与自生成测试错误。 |
| [evaluate.rs](harness/src/bin/evaluate.rs) | 逐题执行各配置，并调用原版判题器、记录统计。 |

### 2.2 解题流程

```mermaid
sequenceDiagram
    participant P as 题面
    participant H as Rust Harness
    participant M as MiMo
    participant C as 临时 Cargo crate
    participant E as 独立评测进程
    participant J as 课程 judge
    P->>H: 读取题面并建立预算
    par 候选生成
        H->>M: 发送题面、Skill 与本机 API 参考
        M-->>H: 返回候选或结构化 exec 请求
    and Verified 的测试分支
        opt 题面缺少公开测试
            H->>M: 独立请求行为测试
            M-->>H: 返回测试源码
        end
    end
    loop 候选修复与验证
        H->>C: 编译候选或运行现有测试
        C-->>H: 返回诊断及行为结果
        opt 诊断要求继续修复
            H->>M: 工具结果与精简诊断
            M-->>H: 新候选或局部修订
        end
    end
    H-->>E: 写出 lib.rs 与 run.json
    E->>J: 用交付的 lib.rs 运行隐藏测试
    J-->>E: 返回官方判定
```

1. **准备题面和上下文。** 调度器按题面创建最小编译环境。Skill 提醒模型检查公开签名、返回类型、资源生命周期、失败路径和边界。带编译反馈的三个模式还从本机 Rust 文档中查找相关定义，优先使用题面要求的稳定版本。
2. **让候选进入 Cargo 循环。** 模型可直接提交候选，也可请求原生 `exec`。工具仅接受 Cargo 编译检查或运行现有行为测试，在临时 crate 中执行，并将结果和调用 ID 返给模型。对于编译器可机器应用的修改，Harness 先本地修改、再重新编译。其他错误回传精简诊断，重复候选复用已记录的诊断。
3. **按模式复核。** Fast 编译通过即可交付。Full 有预算时让模型再审一次契约，复核稿需重新编译。Verified 有公开测试时优先执行公开测试，否则通常与候选请求并行生成一套独立测试。候选编译通过后运行该套件。独立测试若在接口桩或空候选库中复现自身错误，Harness 可修复或重生成测试。有效行为失败仍要修复候选。两次自生成测试均不可用且候选符合编译交付条件时，日志显式记录编译交付。
4. **控制请求和时间。** 每题限 12 次模型请求、285 秒求解预算，整题含判题按 300 秒计。传输故障可以在剩余预算内重试。限时 Verified 的首次候选持续只返回推理时，可提前结束该请求并用较短的交付提示重试。交付后官方判题，报告使用官方结果计分。

### 2.3 最终消融结果

| 配置 | 达标题数 | 有效试次 | 平均耗时 (s) |
| --- | ---: | ---: | ---: |
| V0 | 0/10 | 29 | — |
| Skill | 2/10 | 23 | 59.773 |
| Fast | 10/10 | 21 | 55.446 |
| Full | 10/10 | 21 | 50.532 |
| Verified | 10/10 | 20 | 106.801 |

每题至多三次有效试次，至少两次通过才达标。前两次一过一败时才跑第 3 次，传输错误按同配置补跑。V0 直接取队友入库的 29 次有效判定，单次请求限时 1200 秒。仓库日志只有编译和测试阶段用时，缺少整次耗时。Harness 平均值按有效试次的墙钟时间计算，包含送判时的判题阶段。四种 Harness 总共计入 85 次有效试次。[仓库 V0 判定](gotcha/VALIDATION.md) · [最终逐题数据](harness/experiments/2026-12-17-ablation-majority.json)

Fast、Full 和 Verified 均通过十题。Full 的 03-346 有一次候选在官方测试中触发迭代器边界溢出，按两次通过计分，该题仍达标。Verified 的 20 次有效试次均获官方 PASS，其中 9 次在交付前通过本地行为测试，11 次在生成测试不可用后走编译交付。模块接口、逐题判定及用量见 [B 部分详细报告](harness/REPORT.md)。

## 3. C 部分：项目（待填）

## 4. 分工（待填）

| 成员 | 负责 |
| --- | --- |
| | |
