# B 部分 · Rust 解题 Harness

输入题面，自动生成 `<输出目录>/src/lib.rs`。需要 Python 3.10+、Cargo、原生 Rust 工具链及平台链接器，以及可访问的 MiMo 课程网关。Harness 使用 Python 标准库，无需安装 pip 包。Rust 工具链应支持题面要求的 API，建议与判题端一致。

## 单题解题

从仓库根目录执行。若本机已有仓库外的 `mimo.local.json`，设置 `HARNESS_CONFIG` 指向它。也支持 `MIMO_API_KEY` 或 `MIMO_API_KEY_FILE`，以及 `MIMO_BASE_URL`。默认直连，环境需要代理时可设置 `MIMO_PROXY`。环境变量优先于 JSON，密钥和请求头不会写入实验记录。

```bash
export HARNESS_CONFIG=/path/to/mimo.local.json
./harness/solve.sh gotcha/tasks/03-008-vec2-operator-matrix/prompt.md harness/out/03-008
```

```powershell
$env:HARNESS_CONFIG = (Resolve-Path ..\mimo.local.json).Path
powershell -ExecutionPolicy Bypass -File harness\solve.ps1 gotcha\tasks\03-008-vec2-operator-matrix\prompt.md harness\out\03-008
```

助教可从任意工作目录调用独立提交的 `solve.sh` 或 `solve.ps1`，保持入口与 `src/` 的相对位置即可。例如 `./solve.sh tasks/03-xxx/prompt.md out/03-xxx`。相对路径以调用时的工作目录为准。POSIX 入口会查找 `python3` 或 `python`，Windows 入口也支持 `py`。可用 `PYTHON` 指定解释器路径。

输出目录须为空。生成候选时退出码为 `0`，未获候选时为 `1`，参数或本地配置错误时为 `2`。查看 `run.json` 了解候选的编译状态、模型调用数和 token。`attempt-N.rs` 与 `check-N.txt` 保留各轮作答和编译日志。

## 解题流程

交付默认配置为 `--variant verified --jobs 2 --rounds 4`。它并行生成首份候选和独立测试，总预算为四次模型请求，保留失败反馈驱动的修复机会，并要求候选通过实际行为测试。

1. 将题面和通用 Rust 检查清单发给 `mimo-v2.6-pro`，固定 `temperature=1` 和开启 thinking。`verified`、`full` 与 `fast` 首轮会查当前工具链随附的 `std`、`core` 和 `alloc` 文档，把相关 API 签名、稳定版本、说明和示例发给模型。
2. 将候选写入临时 Cargo crate，串行运行 `cargo check --offline --lib`。若编译器为错误提供了可直接应用到候选文件的 `MachineApplicable` 建议，先尝试本地修复并重新编译。仍需模型修复时，只发送原题、最近的候选和当前诊断。
3. `verified` 对每份能编译的候选执行独立行为测试。`full` 在编译成功后安排一轮模型审查，`fast` 在候选通过编译后输出。`full` 和 `fast` 的后续作答未返回或未通过编译时，保留最近一份能编译的候选。

```powershell
powershell -ExecutionPolicy Bypass -File harness\solve.ps1 gotcha\tasks\03-008-vec2-operator-matrix\prompt.md harness\out\fast-03-008 --variant fast
```

`run.json` 记录解题耗时、成功的本地修复次数，并用 `source` 区分模型作答和编译器修复的候选。编译通过仅验证 Rust 代码可构建。行为、并发或资源约束较重的题可以用 `full` 再做一轮审查。

## 严格行为验证

```powershell
powershell -ExecutionPolicy Bypass -File harness\solve.ps1 gotcha\tasks\03-008-vec2-operator-matrix\prompt.md harness\out\verified-03-008
```

`verified` 优先使用题面中用 `rust,public-test` 或 `rust-test` 围栏标出的 Rust 集成测试，测试通过 `task::` 调用公开接口。题面没有这类测试时，会用同一课程模型只读题面和标准库参考，独立生成并固定一份测试。测试生成占用一次 `--rounds` 请求预算。

独立测试请求提供相关 API 签名和题面明确提到的方法的简短语义说明，要求直接检查核心行为和一个确定的边界。生成测试可调用随 Harness 提供的临时文件、多文件句柄和写锁中毒辅助函数，减少生成样板。题面提供的公开测试仍按原样作为依据。

默认同时生成第一份候选与独立测试。两条请求各自只接收题面和公开参考。候选先返回时立即编译，优先应用编译器的安全建议。如果候选仍有编译错误且独立测试还在生成，可提前发起一次正常的修复请求，复用原有请求预算。同一时刻最多有两个模型请求，课程评测仍逐题执行。可用 `--jobs 1` 恢复串行。日志中的 `early_compile`、`early_compile_repair` 记录这一调度。

遇到连接故障或 HTTP 5xx 且尚未达到请求上限时，`verified` 只补发失败的测试或代码请求，保留另一侧的结果。每侧最多补发一次，且仍计入总请求预算。达到 300 秒的请求已经记为正式 `TIMEOUT`，不补发该请求。日志的 `transport_retries` 记录补发次数。

候选先过编译检查，再在临时 Cargo 工程编译并运行集成测试。模型生成的测试首次出现行为失败时，Harness 在剩余请求预算内让模型对照题面、候选、断言和实际结果找出分歧。行为测试修订只允许修改失败日志定位到的单行 `assert_eq!` 的受支持字面量，包括整数、布尔值、字符串、字符、`None` 和这些字面量的 `Some` 包装。用例输入、测试结构和其他断言必须原样保留。通过检查的修订会与原候选重新运行，复用已有的编译检查结果。越界修改记为 `VERIFY_DISAGREEMENT`，题面提供的测试保持原样。生成测试编译失败时，Harness 仍可用题面声明构建编译桩，确认是测试自身的编译错误后再修复。

只有实际执行的行为测试全部通过才生成 `src/lib.rs`，日志记录测试计数和交付源码的 SHA-256。无可验证候选、零测试通过或存在忽略用例时，入口返回失败。评测会区分 `UNVERIFIED`、正式 `TIMEOUT`、诊断用的 `CLIENT_TIMEOUT` 和服务端明确返回的 `TOKEN_TRUNCATED`。输出目录保留已有的测试和诊断。用 `--verify-timeout` 设置每次测试构建或执行的超时。

答辩时可在解题命令后加 `--solve-timeout 285`，让模型请求和本地编译验证共用 285 秒墙钟预算，留约 15 秒给启动、写结果和判题。开启整题预算的 `verified` 给首次测试和代码请求分别设置 95 秒和 115 秒的尝试上限。默认四次请求预算下，两路可以各自重启一次，测试重试只生成一个最直接的行为用例。若测试先遇到连接故障、重试又达到尝试上限，已有可编译候选时可用最后一次请求继续恢复。尝试上限记为 `ATTEMPT_TIMEOUT`，整题预算耗尽记为 `SOLVE_TIMEOUT`，正式单请求上限仍为 300 秒。未设置整题预算时，仍按原有单请求和本地工具时限运行。

行为断言修订可以用 `rust-test-edit` 返回精确的失败行号和替换期望值。支持借用字面量，例如 `Some(&42)`。Harness 每次只改已经失败的行。修正后若同一测试暴露后续失败断言，剩余预算允许再核查一次。若核查发现是测试输入或准备代码走错分支，可以请求重新生成一次独立测试；重生成只读原题和公开 API 参考，新测试执行通过后才交付。

修复请求携带最新候选、当前诊断和至多两份之前的失败摘要。模型可用 `rust-edit` 只返回修改片段。Harness 只应用能唯一定位且互不重叠的替换，之后仍会编译和验证完整候选。无法定位时，在剩余请求预算内改要完整源码。候选与已失败的源码完全相同时复用原始验证结果，在日志标记 `REPEATED_CANDIDATE`，避免重复运行。

行为测试验证的是测试覆盖的输入与约束。模型生成测试也可能误读题意，覆盖和期望值应与题面核对。评测入口在候选确定后才运行原版课程 `judge`。测试程序在本机执行，临时目录用于隔离工程文件。

题目目录只读取题面。临时 crate 默认使用 Rust 2021 和标准库。题面如含 TOML 代码块，可在 `[dependencies]` 中声明本地已缓存的精确版本，例如 `crate_name = "=1.2.3"`。采用自然语言描述的外部依赖时，候选仍会提交给判题器，缺少依赖可能限制本地编译反馈。

## 本机标准库文档

Harness 用 `rustc --print sysroot` 定位工具链文档。通过 Rustup 管理工具链时，可用 `rustup component add rust-docs` 安装，并用 `RUSTUP_TOOLCHAIN` 为整个运行流程选定工具链。如果题面明确写了 Rust 版本，默认检索会排除晚于该版本稳定的 API，并记录本机文档版本。仅当评测明确以实际工具链版本为准时，可用 `--runtime-rustdoc` 覆盖题面版本筛选，日志会记录该选择。正式题 `03-254` 和 `03-255` 的任务清单要求 Rust 1.100，评测这两题应选用 Rust 1.100 或更高版本及对应的文档。

没有文档或没有相关条目时，继续使用编译反馈。可对 `solve` 或 `evaluate.py` 加 `--no-rustdoc` 关闭检索并跑消融，`skill` 与 V0 继续作为原有对照。运行日志的 `rustdoc` 字段记录状态、工具链和引用的 API。检索范围是本机标准库，第三方 crate 的新 API 或本机工具链尚未提供的 API 仍缺少文档依据。

可用参数 `--rounds N`、`--check-timeout SEC` 和 `--variant skill`。Skill 只使用检查清单并调用一次，用于消融。默认省略 `max_tokens`，可用 `MIMO_MAX_TOKENS` 显式设置正整数，`none` 或 `0` 恢复默认。正式单请求墙钟上限为 300 秒。设置更短的 `MIMO_HTTP_TIMEOUT_SECS` 仅用于诊断，超时记为 `CLIENT_TIMEOUT`。默认使用 SSE 接收流式响应和 usage。可用 `HARNESS_STREAM=0` 切换为普通 JSON。课程配置中的既有网关前缀和带 `/v1` 的 API 基地址均可用。

## 串行实验

```powershell
python harness/src/evaluate.py harness/experiments/runs/dev-01 --variants v0 skill fast full verified --runs 1
```

评测入口需要完整仓库，因为它使用 `gotcha/tasks/` 和 `final/rbench/`。默认在本组正式 10 题上比较 V0 和交付默认配置。当前正式题覆盖六类知识点，可查 [A 部分状态](../gotcha/STATUS.md)。可用多个 `--task 03-xxx` 限定样本。每题、每次重复、每个版本依次执行。`--jobs 2` 仅并行 `verified` 的首轮内部请求。V0 调用原版课程 `baseline`，经回环计量转发向 MiMo 发出一次请求。其他版本使用相同模型参数，并用原版 `judge` 最终评分。V0 在题目临时副本中执行，避免覆盖 A 的实验记录。解题循环不会收到隐藏测试输出。

`summary.json` 保存每次判定、模型调用数、供应商实报 token 和概念分类。统计把正式 `TIMEOUT` 计为翻车。`timeout_stage` 区分模型请求和原版判题器，`judge_verdict` 单列已有候选的原版判题结果。V0 的课程判定与转发器测得的正式判定分别保存，避免把转发器在网关截止后结束请求的响应当成普通 API 错误。报告也给出按全部运行次数计算的通过率。供应商缺报的 token 记为 `null`。运行目录默认被 Git 忽略。

## 离线验证

```powershell
python -m unittest discover -s harness/tests -v
```

测试使用本机假网关与独立 Rust 小题，实际调用课程 `baseline` 和 `judge`。依赖首次构建需从 Cargo 源安装或提前缓存。实验结果和限制见 [实验记录](experiments/README.md)。

| 验证环境 | Harness 回归 | 原版 `judge` 检查 `03-008` 参考解 |
| --- | --- | --- |
| Windows x64，Python 3.14.6，Rust 1.98.1 | 31/31 | PASS |
| Ubuntu WSL x86_64，Python 3.14.4，Rust 1.98.1 | 31/31 | PASS |

两边都覆盖了改名后的独立提交目录、不同调用目录、中文和空格路径以及严格模式的真实 Cargo 验证。另用 Python 3.10 语法规则检查源码，并模拟缺少 `tomllib` 的运行分支。macOS 暂无原生运行记录。

## 课程交付对照

| 要求 | 核对结果 |
| --- | --- |
| 统一自动解题入口 | `solve.sh <题面> <输出目录>`，Windows 同时提供 `solve.ps1`，无需人工干预 |
| 固定课程模型 | `mimo-v2.6-pro`、`temperature=1`、开启 thinking |
| 盲测输入和评分 | 题目目录只读指定题面。隐藏测试由原版 `judge` 在交付候选后执行 |
| V0、消融和成本记录 | 原版 `baseline` 作 V0，保存判定、请求数、供应商 token 和概念分析 |
| 提交材料 | Harness 源码、运行说明、`experiments/`、根目录 `REPORT.md` 的 B 节和 `AI_LOG/` 的 B 记录 |

历史对照来自换题前的本组开发集，覆盖五类题，各取一道。助教盲测使用冻结后的同一入口。
