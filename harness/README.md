# B 部分 · Rust 解题 Harness

## 运行

从仓库根目录构建。将 `HARNESS_CONFIG` 指向包含课程网关地址和凭据的本机 JSON，也可以设置 `MIMO_API_KEY` 或 `MIMO_API_KEY_FILE`。

```sh
cargo build --locked --release --manifest-path harness/Cargo.toml
./harness/solve.sh prompt.md out/ --solve-timeout 285
```

```powershell
cargo build --locked --release --manifest-path harness/Cargo.toml
.\harness\solve.ps1 prompt.md out --solve-timeout 285
```

输出目录须为空。成功交付时写入 `out/src/lib.rs`，请求、验证和判定状态写入 `out/run.json`。退出码 0 表示有源码，1 表示未交付，2 表示配置或 I/O 错误。

## 配置

| 参数 | 行为 |
| --- | --- |
| `--variant skill` | 使用 Rust 检查清单，单次生成候选 |
| `--variant fast` | 加本机 API 文档、Cargo 工具和编译反馈，编译通过后交付 |
| `--variant full` | 编译通过后，在预算内加一次模型契约复核 |
| `--variant verified` | 默认模式。运行公开或独立行为测试，处理候选错误和自生成测试失效 |
| `--jobs 1` | Verified 串行运行候选与生成测试。默认允许两路 |
| `--rounds 12` | 每题最多 12 次请求，含工具后续轮和重试 |
| `--no-exec-tool` / `--no-rustdoc` | 分别关闭模型 Cargo 工具或本机文档检索，可用于对照 |

Verified 若已编译的解答被自生成测试拦下，而复核或替换测试的请求失败，可在时限内交付这份解答给官方判题。`run.json` 记录原本地失败和 `fallback_request_status`，交付状态为 `GENERATED_TESTS_SKIPPED`。题面自带的公开测试仍需通过。

模型为 `mimo-v2.6-pro`，开启 thinking，`temperature=1`。请求默认省略 completion 上限。本次实验显式设置 `MIMO_MAX_COMPLETION_TOKENS=131072`，单请求上限为 300 秒。使用 `--solve-timeout 285` 时，为五分钟整题预算预留判题时间。

## 目录

| 位置 | 内容 |
| --- | --- |
| `src/`、`tests/` | Rust 求解、工具、批量评测和本地回归 |
| `solve.sh`、`solve.ps1` | 课程求解入口 |
| [REPORT.md](REPORT.md) | 架构图、消融结果和失败证据 |
| [experiments/](experiments/README.md) | 现行题单的逐题数据、配置和复现命令 |

## 批量评测与测试

```sh
cargo test --locked --manifest-path harness/Cargo.toml
cargo clippy --locked --manifest-path harness/Cargo.toml --all-targets -- -D warnings
```

批量工具 `evaluate` 按题和配置串行运行。它调用课程仓库的原版 `baseline` 或 `judge`，运行参数见 [实验索引](experiments/README.md)。

## 课程交付对照

求解器只读取题面。实验用十道自有题开发，课程方用组外题执行盲测。出题与隐藏测试证据在 `gotcha/`，AI 辅助过程在 [AI_LOG](../AI_LOG/2026-12-04-B-Harness.md)。
