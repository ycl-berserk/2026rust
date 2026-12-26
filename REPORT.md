# 技术报告

## 0. 总览

| 部分 | 内容 | 状态 |
| --- | --- | --- |
| A · 出题 | 10 道题 + 隐藏测试 + 判题工具 | 题目/测试/工具完成；10/10 基线有效（覆盖 6 类知识点），已交接 |
| B · 解题 | 自动解题 Harness | 严格验证交付、跨平台验证和对照评测入口完成 |
| C · 项目 | [TCanvas 局域网 P2P 协同画布](project/) | Web 与 TUI 可互通，28 项 Rust 测试和 12 项前端测试通过 |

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

## 3. C 部分：TCanvas 局域网 P2P 协同画布

### 3.1 项目背景

实验室多人联调通常涉及多台设备、多个代码版本及不同的运行环境。定位同一测试用例在不同设备上产生差异的原因，需要同时核对源码、执行命令、终端输出和实验记录。上述信息分散在编辑器、终端和即时通信工具中，静态截图也难以反映代码修改后的运行状态，增加了问题复现和结果比对的成本。

图 3-1 从终端共享、源码协同编辑、画布评审、局域网离线运行、组网架构和浏览器接入六个维度，对比了实验室联调场景下的四种协作方案。Visual Studio Live Share 以主持者的工作区为中心，会话的持续运行依赖主持节点在线。sshx 主要提供共享终端，源码评审与实验记录仍需借助其他工具。在线白板便于组织和标注图文资料，但难以直接操作各设备上的开发环境。此外，部分实验室仅开放内网，依赖公网服务或云端账号的协作方式受到限制。

![左侧为实验室联调需求及主客式与对等式架构示意图，右侧为 sshx、Live Share、在线白板和 TCanvas 的功能对比矩阵](project/docs/images/collaboration-comparison.png)

*图 3-1　产品功能与架构对比*

针对上述需求，本项目设计并实现了 **TCanvas 局域网点对点（P2P）协同画布**。系统采用本地优先的设计，各独立节点保留本机工作目录、终端进程和房间状态副本，通过局域网直连同步画布内容。成员可在同一视图中对照多台设备的实验结果，在原设备上重新执行命令，并将评审意见关联到相应的代码或截图。系统运行无需中心服务器或云端账号。

### 3.2 系统功能

TCanvas 以可平移、缩放的无限画布作为工作区，支持交互式终端、代码文件、Markdown 文档以及图片与白板四类协作对象。各对象在画布中具有独立的位置和显示范围，可按实验任务组织布局。

![三名成员在线的工作区，左侧显示 PowerShell 和 Rust 源码，右侧显示图片与 Markdown 文档](project/docs/images/workspace.png)

*图 3-2　TCanvas 多用户协同工作区*

| 协作对象 | 主要功能 | 同步内容 |
| --- | --- | --- |
| 交互式终端 | 在宿主机工作目录中启动系统 Shell，支持远程输入与交互式命令执行 | 终端输入、原始 ANSI 输出流及屏幕快照 |
| 代码文件 | 挂载本地源码，支持语法高亮、协同编辑、行号定位和本地写回 | 文件正文、行号锚点及评审评论 |
| Markdown 文档 | 支持渲染与源码两种编辑模式、表格对齐及与上次保存版本的差异对比（Diff） | 文档正文及评审评论 |
| 图片与白板 | 支持截图粘贴、图钉标注、多色绘制、擦除、撤销和清空 | 图片、图钉、矢量笔迹及像素数据 |

系统将内容同步与视角控制分离。共享内容持续同步，视角控制分为三个层级。默认模式下，各成员独立调整画布视角和窗口滚动位置。单窗口同步模式（`Sync`）仅同步指定窗口的滚动位置，适用于日志比对。全局跟随模式（`Follow`）同步目标成员的画布位置、缩放比例及活动窗口的滚动位置，适用于操作演示和集中评审。

评审评论独立于文件正文存储，可关联指定窗口或代码行区间，并支持标记解决状态。系统同时提供房间聊天、在线状态显示和协作者光标定位，便于成员在保留源文件内容的前提下开展讨论。

如图 3-3 所示，成员可将实验记录、相关源码和终端输出并排显示，通过画笔标注三者的对应关系，便于对照复现步骤与运行结果。

![画布中并排显示 Markdown 文档、Rust 源码与交互式终端，背景层显示画笔标注](project/docs/images/demo.png)

*图 3-3　Markdown 文档、Rust 源码与交互式终端的协同展示界面*

### 3.3 整体架构

TCanvas 采用分层架构，由 Web 前端和 [Rust 工作区](project/Cargo.toml)中的五个 crate 构成。受浏览器沙箱限制，局域网 UDP 广播、系统 Shell 创建和本地工作目录访问由 Rust 宿主负责。Web 前端通过 HTTP 提交操作，通过服务器发送事件（SSE）接收状态更新。全屏终端用户界面（TUI）直接调用 Rust 模块，与 Web 端共用网络协议及数据模型。

![表现层、宿主层、能力层与领域内核层的模块划分及调用关系](project/docs/images/architecture.png)

*图 3-4　TCanvas 整体架构*

| 层次 | 模块 | 主要职责 |
| --- | --- | --- |
| 表现层 | [Web 前端](project/frontend/) | 基于 React 和 TypeScript 实现画布渲染与窗口交互，使用 xterm.js 和 CodeMirror 分别呈现终端和源码 |
| 宿主层 | [tcanvas-desktop](project/crates/tcanvas-desktop/) | 提供静态资源托管、HTTP 接口和 SSE 事件推送，管理本地文件、终端会话及房间存档 |
| 宿主层 | [tcanvas-cli](project/crates/tcanvas-cli/) | 提供统一命令行入口，支持 Web 模式和基于 ratatui 的全屏 TUI 模式 |
| 能力层 | [tcanvas-net](project/crates/tcanvas-net/) | 负责节点发现、TCP 连接管理、消息编解码和状态传输 |
| 能力层 | [tcanvas-pty](project/crates/tcanvas-pty/) | 通过 portable-pty 适配不同操作系统的伪终端（PTY），维护终端输出流及屏幕状态 |
| 领域内核层 | [tcanvas-core](project/crates/tcanvas-core/) | 定义房间、窗口、像素及笔迹模型，实现状态合并、Markdown 表格对齐与本地持久化 |

领域内核不依赖网络或界面框架，状态合并规则可独立测试。Web 与 TUI 采用不同的绘制方式，共享同一套画布数据。Web 端以矢量形式保留笔迹，系统将笔迹光栅化为像素，供 TUI 以字符块显示。TUI 端采用 Bresenham 直线算法补齐相邻采样点之间的像素，生成的像素数据同步至 Web 画布背景层。

### 3.4 局域网通信与并发控制

#### 3.4.1 节点发现与连接管理

[网络模块](project/crates/tcanvas-net/src/transport.rs)每 2 秒通过 UDP 广播节点标识、房间口令摘要及 TCP 监听端口，默认发现端口为 `9527`。同一房间的节点建立 TCP 直连，并在握手阶段核对房间口令的 SHA-256 摘要。广播受限时，可通过 `--connect` 指定对端 TCP 地址。连接建立后，节点每 5 秒发送一次心跳。

[PeerManager](project/crates/tcanvas-net/src/session.rs) 按节点标识 `node_id` 对连接去重。新节点接入时，发送方在持有房间读锁期间，先将完整状态快照加入发送队列，再将该节点的发送通道登记到在线节点表。该顺序保证快照生成与增量订阅之间不会遗漏新的编辑操作。

#### 3.4.2 终端数据传输

共享终端采用原始字节流与文本快照两种数据表示。原始字节流保留 ANSI 颜色和光标控制序列，用于 Web 端实时渲染。文本快照记录当前屏幕内容，用于 TUI 显示及房间状态恢复。

以节点 A 执行 `ls --color=always`、节点 B 通过浏览器查看输出为例，命令仅在节点 A 上执行，输出依次经过以下三个阶段。

1. **输出采集。** [伪终端模块](project/crates/tcanvas-pty/src/terminal.rs)通过独立系统线程读取 Shell 输出，将原始字节写入 `broadcast` 通道，并交由 `vt100::Parser` 更新屏幕状态。环形缓冲区最多保留 256 KiB 的历史输出。
2. **消息分发。** [桌面宿主](project/crates/tcanvas-desktop/src/backend/shells.rs)将输出推送至本机 Web 客户端，同时附加窗口标识和会话标识，经各节点的 TCP 发送队列传输至远端。
3. **接收与渲染。** 节点 B 通过 `mpsc` 通道汇集网络事件，核对会话标识后，经 [SSE 接口](project/crates/tcanvas-desktop/src/http_bridge.rs)将数据推送至浏览器，由 xterm.js 解析控制序列并更新终端界面。

#### 3.4.3 异步任务调度与资源管理

系统基于 Tokio 运行时，通过 `tokio::spawn` 调度网络收发、心跳检测、终端转发和定时保存任务。传输对象通过 `into_halves(self)` 将读写端的所有权分别移交给接收和发送循环。`tokio::select!` 监听两个方向的执行状态，任一方向结束后，系统从节点表中移除失效连接，以便后续重连。

房间状态采用 `Arc<RwLock<RoomState>>` 共享，在线节点表采用相同的读写锁机制。广播任务在读锁保护下取得发送通道列表，释放锁后再分发消息，缩短锁的持有时间。对于阻塞式 I/O，系统通过 `std::thread::spawn` 创建专用线程持续读取 PTY，将文件读取和快照写入等间歇性操作交由 `spawn_blocking` 线程池执行。

#### 3.4.4 访问控制与会话管理

独立节点通过口令摘要匹配房间，当前协议未提供传输加密。浏览器访客通过邀请链接接入，无需另行校验口令，文件读写和命令执行均在提供网页的宿主机上进行。因此，访客服务仅适用于可信局域网内的授权成员。

通过 `@host` 请求在远端创建共享终端时，须由目标宿主授权。宿主可通过 Web 端的 `Ctrl+Shift+K` 或 TUI 端的 `Ctrl+K` 终止本机全部共享终端。刷新网页后，客户端可重新连接仍在运行的会话。Shell 退出或宿主进程重启后，系统仅保留已保存的只读屏幕快照。单个节点离线不影响其余已互连节点之间的协作，但该节点托管的网页和终端会话将不可用。

### 3.5 数据一致性与持久化

#### 3.5.1 版本管理与冲突处理

在去中心化网络中，同一组操作可能以不同顺序到达各节点。系统基于无冲突复制数据类型（CRDT）设计[状态合并机制](project/crates/tcanvas-core/src/crdt.rs)，采用 Lamport 逻辑时钟记录操作顺序，并通过已见版本记录识别并发编辑。

节点接收远端操作后，将本地逻辑时钟更新为本地与远端时间戳的较大值，在生成下一次本地操作前递增计数。对于需要确定唯一版本的字段，系统采用最后写入者优先（LWW）策略，按 `(逻辑时间戳, 节点 ID)` 的字典序比较版本。窗口正文、布局和终端屏幕分别维护版本信息，使内容编辑、窗口移动和终端输出能够独立合并。

![并发版本判定、冲突副本生成及临时文件原子替换流程](project/docs/images/merge-save.png)

*图 3-5　并发冲突处理与房间存档流程*

对于代码和 Markdown 文档，若双方的版本记录均未包含对方本次修改，且正文内容不同，系统将其判定为并发冲突。主窗口保留排序较高的版本，另一版本保存为独立副本并解除本地文件路径绑定，避免两份内容写入同一文件。

[并发编辑恢复测试](project/crates/tcanvas-core/tests/recovery.rs)采用相同初始版本的 `notes.md` 验证上述规则。节点 `alice` 与 `bob` 分别基于版本 100 生成时间戳为 101 的不同正文。根据节点 ID 的排序结果，主窗口保留 `bob` 的版本，`alice` 的版本保存在 `Conflict copy · notes.md` 中。增量操作合并与存档恢复后合并均得到相同的窗口状态。

删除窗口或笔迹时，系统保留删除标记（墓碑），防止延迟到达的操作或历史快照重新创建已删除对象。节点重启时，系统从存档中的正文、布局、像素和墓碑等记录恢复最大逻辑时间戳，确保后续操作的版本连续性。

#### 3.5.2 原子保存与文件写回

系统分别管理房间状态和本地挂载文件。桌面宿主每秒检查一次房间的未保存标记，通过互斥锁串行执行手动保存、定时保存和退出保存。保存任务提取状态快照后，新产生的编辑仍可设置未保存标记，供下一轮保存处理。

[房间存档模块](project/crates/tcanvas-core/src/storage.rs)保留最近一个内容不同的历史版本 `*.previous.tcanvas`。保存时，模块在目标目录创建唯一的临时文件，写入序列化数据并调用 `sync_all()`，随后通过 `drop(file)` 释放文件句柄，最后调用 `rename` 原子替换目标文件。若写入或替换失败，模块清理临时文件并通过 `Result` 返回错误，宿主重新标记未保存状态并安排重试。

[本地文件写回模块](project/crates/tcanvas-desktop/src/backend/persistence.rs)将当前磁盘内容与上次读取的基线进行比对。若文件已由外部程序修改且内容与待保存版本不同，系统拒绝覆盖。远端同步的文件路径不会自动绑定为本机写入目标。

#### 3.5.3 Rust 所有权与借用机制

状态合并接口 `merge_widget(&mut self, incoming: &Widget)` 通过可变借用更新本地房间，通过不可变借用读取传入的窗口数据。合并终端元数据时，内核使用 `std::mem::swap` 交换屏幕缓冲区，保留当前有效的屏幕内容，避免逐行复制。文件保存过程利用 Rust 的资源自动释放机制（RAII），在重命名前显式结束文件句柄的生命周期。

### 3.6 系统部署与运行

首次部署 Web 端时，在仓库根目录执行以下命令构建前端静态资源。仅使用 TUI 时可跳过此步骤。

```bash
cd project/frontend
pnpm install
pnpm run build
cd ..
```

在 `project/` 目录下选择一种方式启动。局域网内各节点使用相同的房间口令，以下以 `lab-demo` 为例。

```bash
# Web 端
cargo run -p tcanvas-desktop -- --room lab-demo --bind 127.0.0.1

# TUI 端
cargo run -p tcanvas-cli -- --tui --room lab-demo --name B
```

Web 端启动后，在本机浏览器访问 `http://127.0.0.1:9528/`。跨设备接入、启动参数及操作说明详见[用户使用手册](project/MANUAL.md)。

### 3.7 系统测试与持续集成

#### 3.7.1 测试方法与结果

Rust 工作区共执行 28 项测试，前端共执行 12 项测试，**合计 40 项，全部通过**。测试覆盖状态合并、网络传输、终端会话、数据恢复和文件写回等功能。

| 测试模块 | 通过数 / 执行数 | 主要测试内容 |
| --- | ---: | --- |
| [tcanvas-core](project/crates/tcanvas-core/tests/) | 12/12 | 乱序操作收敛、笔迹光栅化、删除标记、冲突副本及存档恢复 |
| [tcanvas-net](project/crates/tcanvas-net/tests/) | 6/6 | 错误口令拒绝、双节点状态收敛、大消息分块与顺序保持、旧协议兼容 |
| [tcanvas-desktop](project/crates/tcanvas-desktop/src/) | 6/6 | 保存失败重试、外部修改检测、新节点历史回放、终端资源释放及昵称校验 |
| [tcanvas-cli](project/crates/tcanvas-cli/src/) | 4/4 | 启动参数解析、逻辑时钟恢复、退出保存失败处理及历史终端只读状态 |
| [frontend](project/frontend/src/lib/workspace.test.mjs) | 12/12 | 写回目标校验、异步保存期间的输入保护、断线草稿恢复及房间状态隔离 |
| **合计** | **40/40** | |

网络测试通过 `FrameTransport` 抽象传输层，使用 `tokio::io::duplex` 在内存中模拟双节点通信，验证握手异常、消息传输和状态合并。桌面宿主测试覆盖 PTY 会话的创建、退出与资源释放。

#### 3.7.2 持续集成与质量检查

[GitHub Actions 工作流](.github/workflows/ci.yml)在涉及 `project/**` 或工作流文件的代码推送及拉取请求中触发，在 Ubuntu 环境下依次执行 Rust 格式检查、Clippy 静态分析和工作区测试。[工作区配置](project/Cargo.toml)将 `unwrap_used` 和 `expect_used` 设为 `deny`，Clippy 将编译警告视为错误。

本地验证还包括前端单元测试、TypeScript 类型检查和生产构建，以上检查均通过。前端检查目前独立于 Rust 持续集成流程。完成依赖安装后，可从仓库根目录执行以下命令复现检查。

```bash
cd project
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings -W clippy::unwrap_used
cargo test --workspace
cd frontend
node --test src/lib/workspace.test.mjs
pnpm exec tsc --noEmit
pnpm run build
```

### 3.8 项目总结

本项目实现了面向实验室多设备联调的局域网协同工作区。系统以 Rust 领域内核统一管理画布状态，通过 P2P 协议实现跨节点同步，并通过 Web 与 TUI 两类入口提供交互能力。版本合并、冲突副本及原子保存机制分别处理并发编辑、修改保留和本地存档恢复问题。

## 4. 团队分工

| 负责模块 | 主要负责人 | 核心工作内容 |
| --- | --- | --- |
| **Part A**<br>出题与基准评测 | **喻昌霖** | 10 道有效 Rust 题目设计、隐藏测试构建与基线筛选 |
| **Part B**<br>自动解题 Harness | **朱照宇** | 解题 Agent 流程、本机文档 / Cargo 工具闭环与消融评测 |
| **Part C（TUI）**<br>TCanvas 命令行端 | **黎行健** | CRDT / P2P 核心协议与经典全屏终端界面（`tcanvas-cli`） |
| **Part C（Desktop）**<br>TCanvas 桌面端 | **王明惠** | 桌面桥接服务（`tcanvas-desktop`）与无限画布 Web 前端 |
