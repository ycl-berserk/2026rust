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

默认同时生成第一份候选与独立测试。两条请求各自只接收题面和公开参考，等测试与候选都返回后再验证。后续修复按测试结果依次进行，课程评测仍逐题执行。可用 `--jobs 1` 恢复串行。若并行时测试生成失败，已发出的候选请求仍计入预算。日志中的 `initial_parallel` 记录是否安排了两个初始模型请求。

候选先过编译检查，再在临时 Cargo 工程编译并运行集成测试。行为失败或测试编译失败可以触发修复，下一份候选跑同一组测试。只有测试实际运行并全部通过才生成 `src/lib.rs`，日志记录测试计数和交付源码的 SHA-256。预算耗尽、超时、零测试通过或存在忽略用例时，入口返回失败，保存 `run.json` 及已有的测试源码和诊断，评测中记为 `UNVERIFIED`。用 `--verify-timeout` 设置每次测试构建或执行的超时。

修复请求携带最新候选、当前诊断和至多两份之前的失败摘要。候选与已失败的源码完全相同时复用原始验证结果，在日志标记 `REPEATED_CANDIDATE`，避免重复运行。

行为测试验证的是测试覆盖的输入与约束。模型生成测试也可能误读题意，覆盖和期望值应与题面核对。评测入口在候选确定后才运行原版课程 `judge`。测试程序在本机执行，临时目录用于隔离工程文件。

题目目录只读取题面。临时 crate 默认使用 Rust 2021 和标准库。题面如含 TOML 代码块，可在 `[dependencies]` 中声明本地已缓存的精确版本，例如 `crate_name = "=1.2.3"`。采用自然语言描述的外部依赖时，候选仍会提交给判题器，缺少依赖可能限制本地编译反馈。

## 本机标准库文档

Harness 用 `rustc --print sysroot` 定位工具链文档。通过 Rustup 管理工具链时，可用 `rustup component add rust-docs` 安装，并用 `RUSTUP_TOOLCHAIN` 为整个运行流程选定工具链。如果题面明确写了 Rust 版本，检索会排除晚于该版本稳定的 API，并记录本机文档版本。安装与判题端相同的工具链可以减少签名差异。

没有文档或没有相关条目时，继续使用编译反馈。可对 `solve` 或 `evaluate.py` 加 `--no-rustdoc` 关闭检索并跑消融，`skill` 与 V0 继续作为原有对照。运行日志的 `rustdoc` 字段记录状态、工具链和引用的 API。检索范围是本机标准库，第三方 crate 的新 API 或本机工具链尚未提供的 API 仍缺少文档依据。

可用参数 `--rounds N`、`--check-timeout SEC` 和 `--variant skill`。Skill 只使用检查清单并调用一次，用于消融。每次请求的 token 上限由 `MIMO_MAX_TOKENS` 设置，默认 `32768`。HTTP 超时由 `MIMO_HTTP_TIMEOUT_SECS` 设置。默认使用 SSE 接收流式响应和 usage。可用 `HARNESS_STREAM=0` 切换为普通 JSON。两种传输模式都不自动重试。课程配置中的既有网关前缀和带 `/v1` 的 API 基地址均可用。

## 串行实验

```powershell
python harness/src/evaluate.py harness/experiments/runs/dev-01 --variants v0 skill fast full verified --runs 1
```

评测入口需要完整仓库，因为它使用 `gotcha/tasks/` 和 `final/rbench/`。默认在本组正式 10 题上比较 V0 和交付默认配置。当前正式题覆盖文件锁错误类型、中毒恢复与写锁降级两类，可查 [A 部分状态](../gotcha/STATUS.md)。可用多个 `--task 03-xxx` 限定样本。每题、每次重复、每个版本依次执行。`--jobs 2` 仅并行 `verified` 的首轮内部请求。V0 调用原版课程 `baseline`，经回环计量转发向 MiMo 发出一次请求。其他版本使用相同模型参数，并用原版 `judge` 最终评分。V0 在题目临时副本中执行，避免覆盖 A 的实验记录。解题循环不会收到隐藏测试输出。

`summary.json` 保存每次判定、模型调用数、供应商实报 token 和概念分类。报告同时给出可判卷样本的通过率和按全部运行次数计算的通过率。API 错误、无作答和判题错误单列。供应商缺报的 token 记为 `null`，汇总附上覆盖调用数。每轮子目录保留源码和判题日志。运行目录默认被 Git 忽略。

## 离线验证

```powershell
python -m unittest discover -s harness/tests -v
```

测试使用本机假网关与独立 Rust 小题，实际调用课程 `baseline` 和 `judge`。依赖首次构建需从 Cargo 源安装或提前缓存。实验结果和限制见 [实验记录](experiments/README.md)。

| 验证环境 | Harness 回归 | 原版 `judge` 检查 `03-008` 参考解 |
| --- | --- | --- |
| Windows x64，Python 3.14.6，Rust 1.98.1 | 21/21 | PASS |
| Ubuntu WSL x86_64，Python 3.14.4，Rust 1.98.1 | 21/21 | PASS |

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
