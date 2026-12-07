# B 部分 · Rust 解题 Harness

B 是独立的 Cargo 项目。求解器、模型客户端、本地验证器、标准库文档检索、批量评测和测试均用 Rust 实现。提交时保留本目录的 `Cargo.toml`、`Cargo.lock`、`src/` 和启动脚本。运行需要 Rust、Cargo、本机链接器和可访问的 MiMo 课程网关。首次构建需要下载锁定依赖或使用已有的 Cargo 缓存。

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

- 默认模式为 `verified --jobs 2 --rounds 6`。每题最多 6 次模型请求，初稿、测试生成、工具后续回合和重发都计入。可用 `--rounds` 调整。并行生成初稿与独立行为测试，最多两条模型请求同时进行。初稿提前返回时开始编译，必要时可在测试生成期间修复编译错误。`--jobs 1` 串行运行。
- `verified` 优先使用题面中的 `rust,public-test` / `rust-test` 围栏。生成的测试只基于题面和公开资料。两次生成都无法得到可用测试时，若候选通过 Cargo 编译检查，仍交付源码，记录 `GENERATED_TESTS_SKIPPED` 和 `output_check=CHECK_OK`。生成测试的编译错误通过题面公开签名复现后才计入测试失败。题面测试失败及有效行为断言失败仍需修复。
- 求解模型可用原生 `exec` 工具在当前题的临时 Cargo crate 中执行 `cargo_check` 或 `cargo_test`，并收到对应 `tool_call_id` 的结果。工具只接受候选源码和这两种操作。`--no-exec-tool` 可关闭工具。模型提交的最终源码仍经过本地验证。
- 优先应用 Rust 编译器的 `MachineApplicable` 建议，并重新编译。模型修复可返回完整源码，也可用 `rust-edit` 返回唯一且互不重叠的替换片段。同一候选的失败诊断会复用。
- 模型生成的断言失败时，Harness 核对失败断言和题面。可修正已失败行的期望字面量，或按原题重建一次独立测试。失败诊断、测试源码和候选草稿留在输出目录。
- `full` 在编译通过后再做一轮契约审查，`fast` 在编译通过后交付，`skill` 用于单次请求消融。官方隐藏测试在实验中由原版 `judge` 执行。
- 默认检索本地 Rust 标准库文档并遵循题面版本。可用 `--no-rustdoc` 做消融。仅当评测明确指定实际工具链为准时，使用 `--runtime-rustdoc`。

默认模型为 `mimo-v2.6-pro`，`temperature=1`，开启 thinking。请求默认省略 token 上限，MiMo 官方的 completion 默认上限为 131072 token（128K，含推理与可见输出）。如需显式指定，在环境变量或本机 JSON 中设置 `MIMO_MAX_COMPLETION_TOKENS=131072`。课程网关的实际限制取决于其配置。同一对话后续请求原样附带对应助手消息的 `reasoning_content`。推理原文仅保存在本次求解的内存中，报告记录网关实报的 `cached_tokens` 和推理 token 数。

单请求正式上限为 300 秒，计为 `TIMEOUT`。`--solve-timeout 285` 启用整题解题预算，为答辩判题留出约 15 秒。代码生成可以使用整题剩余时间。遇到网关 HTTP 5xx 或连接中断时，有剩余时间和请求次数才自动重发一次。专用于测试生成或核对的短超时记为 `ATTEMPT_TIMEOUT`，整题期限耗尽记为 `SOLVE_TIMEOUT`。

在限时严格模式下启用 `--jobs 2` 时，候选已编译通过、测试请求超过 45 秒且剩余预算充足，Harness 会用空闲的一路发出备用独立测试请求。两路仍只读取题面和公开 API 参考。生成的测试先用 Rust 语法树排除无断言的空测试，再编译并实际执行。停止等待的请求记为 `HEDGE_CANCELED`，占用一次请求预算。`--test-hedge-after 0` 可关闭备用请求，便于对照。候选重复提交已失败的源码时，Harness 告知模型这个重复结果，并复用工具诊断。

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
