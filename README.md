# 2026rust — Rust 系统开发实践期末大作业

> 3–4 人一组，A 出题 / B Harness / C 项目。
> 当前是 **A 部分的阶段性节点**：正式 10 道题全部满足“3 次里至少 2 次翻车”。
> 9 道围绕 Rust 1.89 的 `File::try_lock*` / `TryLockError`，另有 1 道
> `FileTimes` 题（队友贡献）。工具、候选池、实验数据已整理。

## 先看哪几个文件

| 文件 | 内容 |
| --- | --- |
| `gotcha/README.md` | A 的目录说明：正式题 / 候选 / 证据怎么读 |
| `gotcha/STATUS.md` | **A 的逐题状态**：正解、基线结果、是否有效 |
| `gotcha/CONCEPT_COVERAGE.md` | **概念覆盖对照**：宽松/严格两种口径 |
| `gotcha/BENCHMARKS.md` | 公开 benchmark（SWE-bench Multilingual / GSO / ProgramBench 等）参考 |
| `gotcha/PLAYBOOK.md` | 从 benchmark 失分模式总结的“十种题型” |
| `HANDOFF.md` | A 的交接说明、下一步 |
| `harness/README.md` | B 的边界、目录、运行方式 |
| `project/README.md` | C 的硬性要求、目录、检查命令 |
| `COLLAB.md` | 3–4 人并行时的目录归属、分支、冲突点 |
| `final/rbench/README.md` | judge / baseline 的参数、环境变量、已知坑 |
| `REPORT.md` | 技术报告（A 已写，B/C 待补） |

## 仓库结构

```text
2026rust/
├── gotcha/                     # A：出题
│   ├── tasks/                  # 正式 10 道题（B 按这 10 道开发 Harness）
│   ├── candidates/             # 97 道实验候选（可替换/研究）
│   ├── archive/                # 11 道更早的候选（03-001 … 03-011）
│   ├── PLAYBOOK.md             # “十种题型” + 组合公式
│   ├── playbook.json           # 机器可读词条
│   ├── generate_task.py        # 随机组合生成题目草稿
│   └── STATUS.md               # 逐题状态（先看这个）
├── harness/                    # B：解题 Harness（待组员开始）
├── project/                    # C：独立项目（待组员开始）
├── final/rbench/               # A/B 共用：judge + baseline
├── experiments/hard_algo/      # IOI 级难题 + 真实测试点实验场
├── AI_LOG/                     # 与 AI 的过程记录
├── REPORT.md                   # 技术报告
├── HANDOFF.md                  # A 交接
└── COLLAB.md                   # 协作约定
```

## A 部分：正式 10 道题

| 编号 | 题目 | 考点 | 基线证据 |
| --- | --- | --- | --- |
| `03-112` | sys-bundle | 文件锁 + pipe + Cell | 2/2 `COMPILE_ERROR` |
| `03-122` | lock-shared | 共享锁 / 排他锁 | 前 3 次 2 次 `COMPILE_ERROR` |
| `03-170` | lock-exclusive-bool | `try_lock` → `Result<bool, io::Error>` | 3/3 `COMPILE_ERROR` |
| `03-176` | lock-len-exclusive | 排他锁 + 读取长度 | 3/3 `COMPILE_ERROR` |
| `03-177` | lock-truncate | 排他锁 + 清空文件 | 3/3 `COMPILE_ERROR` |
| `03-197` | lock-file-two | 同时锁两个文件 | 2/3 `COMPILE_ERROR` |
| `03-204` | lock-is-busy | 忙闲判断 | 3/3 `COMPILE_ERROR` |
| `03-210` | lock-busy-option | 返回 `Option<bool>` | 3/3 `COMPILE_ERROR` |
| `03-212` | lock-busy-tuple | 返回 `(bool, u64)` | 3/4 有效样本翻车 |
| `03-154` | copy-file-times | `FileTimes` / `File::set_times` | 4 次 `TEST_FAIL` |

- 正解：10/10 `PASS`；隐藏测试能抓住模型真实错答。
- 有效性：**10/10**。9 道锁题的共同根因是 1.89 的
  `File::try_lock*` 返回 `Result<(), TryLockError>`，模型反复把它当
  `bool` / `io::Result<bool>` / `io::Error` 使用；`03-154` 则考
  `FileTimes` / `File::set_times` 的时序契约。
- 这不是“10 道完全不同的概念”，而是同一根因下的 10 种独立行为/返回形状；
  为什么这样设计见 `gotcha/STATUS.md` 和 `gotcha/IDEAS.md`。
- 详细证据（每次运行、每个候选）见 `gotcha/STATUS.md`。

### 题目格式

```text
tasks/03-xxx/
  prompt.md        # 给模型看的题面
  Cargo.toml       # 包名固定为 task；rust-version = "1.91"
  src/lib.rs       # 正解
  tests/hidden.rs  # 隐藏测试（use task::...）
  ai/attempt*.rs   # 基线模型作答
  ai/result*.txt   # 判定 + 输出
  why.md           # AI 错在哪、什么概念、正确思路
```

## 判题工具（final/rbench）

```powershell
cd final\rbench

# 判正解 / 任意候选
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-112-sys-bundle `
    ..\..\gotcha\tasks\03-112-sys-bundle\src\lib.rs

# 基线直出（一次直出、不重试、无 tools）
$env:MIMO_API_KEY  = "..."
$env:MIMO_BASE_URL = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1"
# $env:MIMO_PROXY = "http://127.0.0.1:7897"   # 直连超时再加
$env:MIMO_MAX_TOKENS = "8192"                 # 默认 32768；8k 更快
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-112-sys-bundle --runs 3

# 10 题自检
powershell -ExecutionPolicy Bypass -File .\check_a.ps1
```

`baseline` 的请求体只有 `messages / temperature / thinking / max_tokens`，
**没有 tools，不会联网搜索**；system prompt 是「你是 Rust 程序员，只输出 lib.rs」。
API key 只从环境变量读取，**不要提交**。

## 关键结论（写报告/答辩可以直接用）

1. 官方基线：`mimo-v2.6-pro`、`temperature = 1`、`thinking = enabled`；
   PPT 没规定 `max_tokens`，我们默认 32768，可用 `MIMO_MAX_TOKENS` 覆盖。
2. 模型自报知识截止 **2025-06-30**（不是官方文档写的 2024-12）；
   1.88 及以前的 std API 它基本都会，1.89–1.91 的 `TryLockError` 是少数稳定点。
3. 幂等/边界类题（分配次数、Unicode、NaN、size_hint）它都能过；
   真正有效的是“新错误类型 + 旧调用习惯”这种版本漂移。正式 10 道中 9 道围绕
   `File::try_lock*`，用不同返回形状把同一个坑拆成独立任务；另 1 道是
   `03-154` 的 `FileTimes` 时序题。
4. IOI 级难题在 8k/32k 预算下经常“想不完”（`finish_reason=length`）或网关超时；
   `experiments/hard_algo/` 里有 `triples` / `obstacles` 的真实测试点，可继续研究。

## B / C 并行

- B：只看 `gotcha/tasks/` 的 10 道题，不要改题；入口和实验记录见 `harness/README.md`。
- C：独立 workspace，不要复用 B 的 Harness；要求见 `project/README.md`。
- 分支、目录归属、冲突点见 `COLLAB.md`。

## 出题手册和生成器

```powershell
python gotcha/generate_task.py --seed 20261202 --count 3
python gotcha/generate_task.py --seed 7 --count 1 --prefer livecode
```

输出到 `gotcha/generated/`（已 gitignore），每份含 `brief.md` + `meta.json`。
