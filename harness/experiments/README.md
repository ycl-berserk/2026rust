# B 部分实验记录

- [实验报告](../REPORT.md) 说明架构、工具、Skill、主对照实验及失败归因。
- [历史实测与回放](HISTORY.md) 保留迁移记录、五分钟复测、现场流程和补测。

- [2026-12-16 十题五配置对照](2026-12-16-ablation.json) 主表保留 50 条运行、共 116 次模型请求。03-279 的五条记录均来自同口径复测，`replacement.original_rows` 和 `replacement.original_groups` 保存原轮观测及原轮汇总。
- [2026-12-16 V0 三次复测](2026-12-16-v0-baseline-three-trials.json) 每题三次中至少两次官方 PASS 才算成功。十题中 2 题达标，记录 30 次逐题判定、请求用量和诊断。
- [2026-12-16 03-279 单题复测](2026-12-16-03-279-retest.json) 使用当前 Verified 和五分钟总预算，144.826 秒通过官方 2/2。候选请求在 65.229 秒返回携带完整源码的 `exec` 调用。两次自生成测试请求达到内部尝试时限，Harness 复用编译通过的工具候选并交付。
- [2026-12-16 03-279 三次串行复测](2026-12-16-03-279-three-retests.json) 沿用同一 Verified 二进制、题面和原版判题器。三次均通过官方 2/2，总耗时分别为 240.863、155.502 和 110.452 秒。前两次首轮候选约 120 秒时仍只有推理，触发重试后均通过 `exec` 获得源码。第三次未触发该重试。三次均完成本地行为验证。

## 复现

从项目根目录编译 `evaluate`。`--repo` 接受含课程 `final/rbench` 与十道正选题的仓库快照。使用空输出目录，配置指向带课程网关凭据的本机 JSON。十道题每题每配置运行一次，增加 `--runs` 可以重复采样。

```powershell
cargo build --locked --release --manifest-path harness/Cargo.toml
$env:HARNESS_CONFIG = 'C:\path\to\mimo.local.json'
$env:MIMO_HTTP_TIMEOUT_SECS = '300'
$env:MIMO_MAX_COMPLETION_TOKENS = '131072'
$env:RUSTUP_TOOLCHAIN = '1.100.0'
$snapshot = 'C:\path\to\course-repo'
.\harness\target\release\evaluate.exe harness/out/dev-ablation --repo $snapshot --variants v0 skill fast full verified --runs 1 --solve-timeout 300 --judge-timeout 30 --jobs 2 --rounds 12
```

`summary.json` 每结束一次运行就更新。原始诊断存于各题的 `run-1/<配置>/`，V0 包含课程工具输出 `baseline-result.txt`，Harness 配置包含 `run.json`、`check-*.txt` 和实际送判时的 `judge.log`。归档 JSON 保留逐次判定、调用和供应商用量、程序与候选哈希，以及用于解释失败的诊断行。

V0 的三次口径沿用上面的环境变量和课程快照，单独串行运行十题。每题三个试次中至少两次收到课程判题器的 `PASS`，该题才计为成功。逐次产物在对应的 `run-1/v0/`、`run-2/v0/` 和 `run-3/v0/`。

```powershell
.\harness\target\release\evaluate.exe harness/out/baseline-three --repo $snapshot --variants v0 --runs 3 --solve-timeout 300 --judge-timeout 30 --jobs 2 --rounds 12
```
