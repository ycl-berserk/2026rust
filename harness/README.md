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

- 默认模式为 `verified --jobs 2 --rounds 4`。并行生成初稿与独立行为测试，最多两条模型请求同时进行。初稿提前返回时开始编译，必要时可在测试生成期间修复编译错误。`--jobs 1` 串行运行。
- `verified` 优先使用题面中的 `rust,public-test` / `rust-test` 围栏。生成的测试只基于题面和公开标准库资料。编译与测试在临时 Cargo crate 中运行，行为测试实际执行并通过后才写入交付源码。
- 优先应用 Rust 编译器的 `MachineApplicable` 建议，并重新编译。模型修复可返回完整源码，也可用 `rust-edit` 返回唯一且互不重叠的替换片段。同一候选的失败诊断会复用。
- 模型生成的断言失败时，Harness 核对失败断言和题面。可修正已失败行的期望字面量，或按原题重建一次独立测试。失败诊断、测试源码和候选草稿留在输出目录。
- `full` 在编译通过后再做一轮契约审查，`fast` 在编译通过后交付，`skill` 用于单次请求消融。官方隐藏测试在实验中由原版 `judge` 执行。
- 默认检索本地 Rust 标准库文档并遵循题面版本。可用 `--no-rustdoc` 做消融。仅当评测明确指定实际工具链为准时，使用 `--runtime-rustdoc`。

默认模型为 `mimo-v2.6-pro`，`temperature=1`，开启 thinking，请求省略 `max_tokens`。单请求正式上限为 300 秒，计为 `TIMEOUT`。`--solve-timeout 285` 启用整题解题预算，为答辩判题留出约 15 秒。该模式下，严格验证分别为首次测试和代码生成设置 95 秒、115 秒的尝试上限，在请求预算内重试。两类本地期限分别记为 `ATTEMPT_TIMEOUT` 和 `SOLVE_TIMEOUT`。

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
