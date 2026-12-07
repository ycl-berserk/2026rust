# final/rbench：判题与基线工具

> A/B 共用的小工具：`judge` 判任意 `lib.rs`，`baseline` 让基线模型直接作答。
> 改 `src/` 之前先在群里说一声，B 的实验依赖它。

## 两个二进制

### judge

```powershell
cargo run --release --bin judge -- <题目目录> <候选 lib.rs>
```

- 把候选代码写进题目副本的 `src/lib.rs`；
- 只跑 `tests/*.rs`，**不跑**候选自己写的单元测试；
- 最后输出：

```text
VERDICT: PASS | COMPILE_ERROR | TEST_FAIL | TIMEOUT | API_ERROR | JUDGE_ERROR
```

### baseline

```powershell
cargo run --release --bin baseline -- <题目目录> [--runs N] [--tag NAME]
```

- 读 `<题目目录>/prompt.md`，直接请求模型，不重试、无 tools；
- 把作答写到 `ai/attempt[-tag].rs`，判定写到 `ai/result[-tag].txt`；
- `--runs 3` 串行跑 3 次；要并行就开多个进程，每次给不同 `--tag`。

## 环境变量

| 变量 | 作用 | 默认 |
| --- | --- | --- |
| `MIMO_API_KEY` | API key，**不要提交** | 必填 |
| `MIMO_BASE_URL` | 网关地址 | 内置 |
| `MIMO_PROXY` | HTTP 代理，直连超时再加 | 无 |
| `MIMO_MODEL` | 模型名 | `mimo-v2.6-pro` |
| `MIMO_MAX_TOKENS` | 输出/推理预算；默认 `131072`（128k）；`none` / `0` 表示不传 | `131072` |
| `MIMO_HTTP_TIMEOUT_SECS` | 单次 HTTP 超时；超时判定为 `TIMEOUT`（计入翻车） | `1200` |
| `RBENCH_TEST_TIMEOUT_SECS` | 单次 `cargo test` 超时 | `120` |

默认 `max_tokens=131072`（128k）。如果模型一直 thinking，请求会挂到
`MIMO_HTTP_TIMEOUT_SECS`（默认 1200 秒）才返回 `TIMEOUT`；
`MIMO_MAX_TOKENS=none/0` 可以退回“不传”。

## 一键脚本

```powershell
# 只判 10 道正式题的正解
powershell -ExecutionPolicy Bypass -File .\check_a.ps1 -SkipBaseline

# 正解 + 每题 baseline 3 次（慢，且会覆盖 ai/result.txt）
powershell -ExecutionPolicy Bypass -File .\check_a.ps1
```

结果写到 `gotcha/VALIDATION.md`。

## 已知坑

- 并发 > 2 时网关容易 `API_ERROR`；这不是题的结果，不要计入翻车。
- 32k 长请求可能 20 分钟不返回；建议先用 8k 快速筛，再用 32k 确认。
- `judge` 会在临时目录里编译，题目目录本身不会被改。
