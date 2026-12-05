# 协作约定（3–4 人并行）

## 目录归属

| 目录 | 负责人 | 说明 |
| --- | --- | --- |
| `gotcha/` | A | 题目、正解、隐藏测试、playbook、状态 |
| `harness/` | B | agent loop、工具、实验记录 |
| `project/` | C | workspace、crates、CI、测试 |
| `final/rbench/` | A + B 共用 | judge/baseline；改之前先在群里说 |
| `REPORT.md` / `AI_LOG/` | 全员 | 分段写，避免同时改同一段 |

## 分支与提交

- `main` 保持可运行；
- 每人开自己的分支：`feat/a-tasks`、`feat/b-harness`、`feat/c-project`；
- 合并前至少跑一遍：

```powershell
cd final\rbench
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-008-vec2-operator-matrix `
    ..\..\gotcha\tasks\03-008-vec2-operator-matrix\src\lib.rs
```

- 提交信息用 `feat:` / `fix:` / `docs:` / `exp:` 前缀。

## 不要提交

- API key、`.env`、个人 token；
- `target/`、测试数据 zip、`experiments/hard_algo/*/data/`（已 gitignore）；
- 别人的实验输出。

## 并行时容易冲突的地方

1. `README.md` / `REPORT.md`：按小节分工，别同时改同一段；
2. `final/rbench/src/`：改工具要先说，B 的实验依赖它；
3. `gotcha/tasks/`：B 只读，不改题面和隐藏测试；
4. `Cargo.lock`：C 的 workspace 和 rbench 各自独立，不要互相覆盖。
