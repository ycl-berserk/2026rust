# B 部分：解题 Harness

> 目标：输入 `gotcha/tasks/<task>/prompt.md`，自动输出 `src/lib.rs`，不靠人干预；
> 用 `final/rbench` 的 `judge` 判分，和 `baseline`（V0）对比通过率、调用次数、token。

## 边界

- **不要修改** `gotcha/tasks/` 里的题面、正解、隐藏测试；要改先和 A 负责人说。
- **只调用基线模型** `mimo-v2.6-pro`（固定），不要换模型做最终成绩。
- 不要用隐藏测试反推答案；开发期只能用自己组的题 + 公开示例。
- 不要把 API key 写进仓库。

## 建议目录

```text
harness/
├── solve.sh / solve.ps1      # 统一入口
├── src/                      # agent loop / 工具 / skill
├── experiments/              # 配置、日志、token/调用次数
└── README.md
```

统一入口约定：

```bash
./solve.sh gotcha/tasks/03-290-rwlock-downgrade/prompt.md out/03-290/
# 输出 out/03-290/src/lib.rs
```

## 推荐流程

```powershell
# 1) 用 judge 判 harness 产物
cd final\rbench
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-290-rwlock-downgrade `
    ..\..\harness\out\03-290\src\lib.rs

# 2) 和 baseline 对比
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-290-rwlock-downgrade --runs 3
```

判分只看 `tests/hidden.rs`，不跑 AI 自己写的单元测试。

## 当前 A 的状态

先看 `gotcha/STATUS.md`。当前正式 10 道全部有效，覆盖 5 个独立失败根因
（`TryLockError`、`FileTimes`、锁降级、零初始化分配、零分配格式化）。
B 的 Harness 可以在这 10 道上迭代，但报告里要区分
“题本身容易”和“Harness 有效”。

## 实验记录

每次实验至少记录：

- 配置（轮数、工具、prompt、skill）；
- 调用次数、token；
- 每题判定（PASS / COMPILE_ERROR / TEST_FAIL / TIMEOUT）；
- 和 baseline V0 的对比。

结果放 `harness/experiments/`，不要覆盖别人的记录。
