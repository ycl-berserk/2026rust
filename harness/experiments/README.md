# B 部分实验记录

| 文件 | 内容 |
| --- | --- |
| [最终消融数据](2026-12-17-ablation-majority.json) | 四种 Harness 的逐题判定、有效耗时、模型用量和网关补跑，含 V0 原始判定路径及文件哈希 |
| [A 部分基线索引](../../gotcha/VALIDATION.md) | V0 的课程原版记录，单请求 1200 秒 |

## 复现现行题单

固定题单和课程判题器为 `02d15a9` 的版本，从带有本次 Harness 的仓库运行。以 Windows 为例。

```powershell
cargo build --locked --release --manifest-path harness/Cargo.toml
$env:HARNESS_CONFIG = 'C:\path\to\mimo.local.json'
$env:MIMO_HTTP_TIMEOUT_SECS = '300'
$env:MIMO_MAX_COMPLETION_TOKENS = '131072'
$env:RUSTUP_TOOLCHAIN = '1.100.0'
.\harness\target\release\evaluate.exe harness/out/new-ten-modes --repo $PWD.Path --variants skill fast full --runs 1 --solve-timeout 285 --judge-timeout 15 --jobs 2 --rounds 12
```

Verified 用同一题单逐题执行 `solve.ps1 <prompt.md> <out> --variant verified --solve-timeout 285 --jobs 2 --rounds 12`，随后在 300 秒总预算的剩余时间内运行原版 `judge`。传输错误的单题补跑沿用同一参数。V0 使用队友已入库的 128k / 20min 基线记录，判定规则和有效次数见 [B 部分报告](../REPORT.md)。

补跑时，Skill、Fast、Full 可用上面的命令加 `--task <题号>` 并只选一个配置，Verified 用同一题面重复求解。每次使用独立输出目录。前两次结果一过一败时才执行第 3 次。

`evaluate` 每次试次结束后更新 `summary.json`。当前归档保留候选哈希、请求状态、供应商实报用量与诊断片段。运行生成的候选源码、临时测试和构建产物保存在本地忽略目录。
