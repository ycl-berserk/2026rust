# B 部分 · Rust 解题 Harness

B 是独立的 Cargo 项目。求解器、模型客户端、本地验证器、标准库文档检索、批量评测和测试均用 Rust 实现。提交时保留本目录的 `Cargo.toml`、`Cargo.lock`、`src/` 和启动脚本。运行需要 Rust、Cargo、本机链接器和可访问的 MiMo 课程网关。首次构建需要下载锁定依赖或使用已有的 Cargo 缓存。

| 位置 | 内容 |
| --- | --- |
| `solve.sh` / `solve.ps1` | 课程统一求解入口 |
| `src/` / `tests/` | Rust 求解、工具、批量评测与本地回归 |
| [REPORT.md](REPORT.md) | B 部分详细报告与实验结论 |
| [experiments/](experiments/README.md) | 主实验数据、复现命令和历史记录 |

## 构建与运行

从仓库根目录预编译二进制，答辩计时从解题命令启动算起。

```sh
cargo build --locked --release --manifest-path harness/Cargo.toml
./harness/solve.sh prompt.md out/ --solve-timeout 285
```

```powershell
cargo build --locked --release --manifest-path harness/Cargo.toml
.\harness\solve.ps1 prompt.md out\ --solve-timeout 285
```

脚本只把参数交给 Cargo 二进制。也可以直接运行 `harness/target/release/solve`，Windows 下为 `solve.exe`。路径以调用时的目录为准，输出目录必须为空。交付文件为 `<输出目录>/src/lib.rs`，运行日志为 `run.json`。有产出退出码为 0，未交付为 1，配置或 I/O 错误为 2。

将 `HARNESS_CONFIG` 指向仓库外的本机 JSON，或使用 `MIMO_API_KEY` / `MIMO_API_KEY_FILE`。可在 JSON 或环境中配置 `MIMO_BASE_URL` 和 `MIMO_PROXY`，环境变量优先。配置文件及密钥保持在提交之外。

## 解题流程

- 默认模式为 `verified --jobs 2 --rounds 12`。每题最多 12 次模型请求，初稿、测试生成、工具后续回合和重发都计入。可用 `--rounds` 调整。并行生成初稿与独立行为测试，最多两条模型请求同时进行。初稿提前返回时开始编译，必要时可在测试生成期间修复编译错误。`--jobs 1` 串行运行。
- `verified` 优先使用题面中的 `rust,public-test` / `rust-test` 围栏。生成的测试只基于题面和公开资料。两次生成都无法得到可用测试时，若候选通过 Cargo 编译检查，仍交付源码，记录 `GENERATED_TESTS_SKIPPED` 和 `output_check=CHECK_OK`。生成测试的编译错误通过题面公开签名复现后才计入测试失败。题面测试失败及有效行为断言失败仍需修复。
- 自生成测试的 `assert_eq!` 失败时，复核可只修改失败行的期望字面量，包括浮点元组。Harness 保持输入表达式和其余测试源码，重跑验证。无法安全应用修订时，可重新独立生成一套测试。
- 求解模型可用原生 `exec` 工具在当前题的临时 Cargo crate 中执行 `cargo_check` 或 `cargo_test`，并收到对应 `tool_call_id` 的结果。工具只接受候选源码和这两种操作。`--no-exec-tool` 可关闭工具。模型提交的最终源码仍经过本地验证。
- 在设置了 `--solve-timeout` 的验证模式下，工具中通过 Cargo 检查且覆盖题面公开接口的完整候选可以直接进入 Harness 的本地验证流程，省去让模型重复输出同一份代码的请求。行为验证使用与普通候选相同的流程。
- 自生成行为测试出现断言失败时，Harness 可以用空的候选库重新运行该断言及其局部测试数据。若重现同一对比较值，移除该断言并重新运行剩余测试。题面附带的测试照常执行。
- `--candidate-reasoning-timeout` 默认 120 秒。有求解时限且还预留至少 90 秒重试时间时，首轮流式请求如果只输出推理、没有源码或工具调用，Harness 可以用简短的交付提示重试一次。重试继续使用原模型和工具设置，并共享原求解截止时间。设为 `0` 可关闭这项机制。
- 首轮可在等待独立测试时处理 `cargo_check`；`cargo_test` 使用已就绪的测试。模型把工具标记混入正文时，Harness 会要求重新输出完整 Rust 源码。组合题按题面可解析的公开声明检查生成测试是否覆盖各入口。当编译器确认自生成测试使用错误的 `use crate::task::…` 导入或漏掉文件 fixture 的 `Result` 解包时，Harness 就地修正测试并重新运行。修复自生成测试的模型请求为交付预留 5 秒。
- 工具执行后，剩余不足 60 秒时直接索要源码，少于 10 秒时停止新增模型回合。限时验证中，两次自生成测试不可用时，可以交付由工具编译通过、包含题面可识别公开入口且无占位宏的候选。该路径在 `run.json` 标为 `used_tool_checkpoint`，判定仍为 `CHECK_OK`。
- 优先应用 Rust 编译器的 `MachineApplicable` 建议，并重新编译。模型修复可返回完整源码，也可用 `rust-edit` 返回唯一且互不重叠的替换片段。同一候选的失败诊断会复用。
- 模型生成的断言失败时，Harness 核对失败断言和题面。可修正已失败行的期望字面量，或按原题重建一次独立测试。失败诊断、测试源码和候选草稿留在输出目录。
- `full` 在编译通过后再做一轮契约审查，`fast` 在编译通过后交付，`skill` 用于单次请求消融。官方隐藏测试在实验中由原版 `judge` 执行。
- 默认检索本地 Rust 标准库文档并遵循题面版本。题面明确引用 `str::...`、`f64::...` 等接收者时才检索对应的原始类型方法。可用 `--no-rustdoc` 做消融。仅当评测明确指定实际工具链为准时，使用 `--runtime-rustdoc`。

默认模型为 `mimo-v2.6-pro`，`temperature=1`，开启 thinking。请求默认省略 token 上限，MiMo 官方的 completion 默认上限为 131072 token（128K，含推理与可见输出）。如需显式指定，在环境变量或本机 JSON 中设置 `MIMO_MAX_COMPLETION_TOKENS=131072`。课程网关的实际限制取决于其配置。同一对话后续请求原样附带对应助手消息的 `reasoning_content`。推理原文仅保存在本次求解的内存中，报告记录网关实报的 `cached_tokens` 和推理 token 数。

单请求正式上限为 300 秒，计为 `TIMEOUT`。`--solve-timeout 285` 启用整题解题预算，为答辩判题留出约 15 秒。首轮代码生成可以使用整题剩余时间。遇到网关 HTTP 5xx 或连接中断时，有剩余时间和请求次数才短暂退避并自动重发一次。并行的代码请求及其重发均连接失败时，如果独立测试已就绪且解题时间至少剩 25 秒，再发一次只索要源码的请求。专用于测试生成或核对的短超时记为 `ATTEMPT_TIMEOUT`，整题期限耗尽记为 `SOLVE_TIMEOUT`。

在限时严格模式下启用 `--jobs 2` 时，候选已编译通过、测试请求超过 45 秒且剩余预算充足，Harness 会用空闲的一路发出备用独立测试请求。两路仍只读取题面和公开 API 参考。生成的测试先用 Rust 语法树排除无断言的空测试，再编译并实际执行。停止等待的请求记为 `HEDGE_CANCELED`，占用一次请求预算。`--test-hedge-after 0` 可关闭备用请求，便于对照。候选重复提交已失败的源码时，Harness 告知模型这个重复结果，并复用工具诊断。

在限时严格模式的候选流式请求中，若有重试额度和足够的剩余时间，默认允许最多 120 秒没有响应数据。每次收到 HTTP 响应或正文数据后重新计时。触发时记为 `UPSTREAM_IDLE`，按请求预算恢复一次，直接索要完整源码。恢复请求使用剩余时间。`--candidate-idle-timeout 0` 关闭空闲监测，适用于会长时间缓冲输出的网关。`run.json` 记录响应头耗时和接收字节数。

## 批量评测与测试

批量入口需要完整仓库。它按题、试次和版本串行运行，在独立任务副本中调用课程原版 `baseline`，候选交付后调用课程原版 `judge`。可用 `--repo` 指定课程仓库，用 `--task` 选择一个或多个题目。

```sh
cargo run --locked --release --manifest-path harness/Cargo.toml --bin evaluate -- harness/out/eval --variants v0 skill fast full verified --runs 1
cargo test --locked --manifest-path harness/Cargo.toml
cargo clippy --locked --manifest-path harness/Cargo.toml --all-targets -- -D warnings
```

逐次判定、请求状态、供应商实报 token 和分组汇总见 `summary.json`。历史版本的数据及运行条件见 [实验记录](experiments/README.md)。

## 课程交付对照

| 项目 | 交付 |
| --- | --- |
| 独立 Rust 项目 | `Cargo.toml`、`Cargo.lock`、`src/`、`tests/` |
| 一条命令 | `solve.sh <题面> <输出目录>`，Windows 提供 `solve.ps1` |
| 输入边界 | 解题端读取题面，评测端在候选确定后调用官方判题器 |
| 固定模型与计分 | `mimo-v2.6-pro`、`temperature=1`、开启 thinking，正式请求超时 300 秒 |
| 提交材料 | 源码、运行说明、实验记录、根报告的 B 部分和 B 部分 AI 记录 |
