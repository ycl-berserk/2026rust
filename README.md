# 2026rust — Rust 系统开发实践期末大作业

> 3–4 人一组，A 出题 / B Harness / C 项目。
> 当前是 **A 部分定稿（2026-12-07）**：正式 10 道题在助教新口径
> **128k（`max_tokens=131072`）/ 20 分钟**下全部满足“3 次里至少 2 次翻车”，
> 正解 10/10 `PASS`，覆盖 **9 类知识点**。
> 工具链 **1.100.1**；140+ 道候选在 `gotcha/candidates/`。
>
> **注意**：网关在 **851 秒（约 14 分 11 秒）** 会返回 HTTP 500，
> 所以长思考题目前无法作为 20 分钟 `TIMEOUT` 证据；
> 最终 10 道全部是**真实的编译错误 / 测试失败**，不依赖 TIMEOUT。
> 详见 `gotcha/MEASUREMENT-2026-12-07.md`。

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
│   ├── candidates/             # 100+ 道实验候选（可替换/研究）
│   ├── archive/                # 10 道更早的候选（03-001 … 03-011）
│   ├── PLAYBOOK.md             # “十种题型” + 组合公式
│   ├── playbook.json           # 机器可读词条
│   ├── generate_task.py        # 随机组合生成题目草稿
│   └── STATUS.md               # 逐题状态（先看这个）
├── harness/                    # B：解题 Harness 与串行评测
├── project/                    # C：独立项目（待组员开始）
├── final/rbench/               # A/B 共用：judge + baseline
├── experiments/hard_algo/      # IOI 级难题 + 真实测试点实验场
├── AI_LOG/                     # 与 AI 的过程记录
├── REPORT.md                   # 技术报告
├── HANDOFF.md                  # A 交接
└── COLLAB.md                   # 协作约定
```

## A 部分：正式 10 道题

| 编号 | 题目 | 考点 | 基线证据（128k / 20min） |
| --- | --- | --- | --- |
| `03-008` | vec2-operator-matrix | 运算符 trait 矩阵（`Sum` 在 `std::iter`） | C / C（2/2） |
| `03-269` | lock-trio | `TryLockError` 三函数 | P / C / C（2/3） |
| `03-279` | recover-downgrade | 中毒恢复 + 原子降级 | C / C / C（3/3） |
| `03-306` | lock-both-shared | 共享锁 + 失败清理 | P / C / C（2/3） |
| `03-330` | downgrade-and-pipe | 降级 + `std::io::pipe` | C / P / C（2/3） |
| `03-332` | downgrade-and-wake | 降级 + `std::task::Wake` | C / C / P（2/3） |
| `03-335` | lock-trio-and-share-mode | 锁 trio + Windows `share_mode(0)` | C / C / C（3/3） |
| `03-336` | lock-trio-and-atomic | 锁 trio + `AtomicUsize::try_update` | C / TEST_FAIL / C（3/3） |
| `03-337` | shared-cleanup-and-interval | 共享锁清理 + `TryFrom` 校验 | C / P / C（2/3） |
| `03-338` | shared-cleanup-and-countdown | 共享锁清理 + 迭代器 trait 矩阵 | C / C / P（2/3） |

（C = `COMPILE_ERROR`，P = `PASS`。被本地超时误杀或网关 `API_ERROR` 的运行不计入。）

- 正解：10/10 `PASS`（`check_a.ps1 -SkipBaseline`，2026-12-07）。
- 有效性：**10/10**，覆盖 **9 类知识点**，全部是真实编译/测试失败。
- 12-07 移回候选：`03-170`、`03-268`、`03-304`、`03-318`、`03-319`、`03-322`；
  更早的 `03-154/176/177/204/210/212/290/292/294/275/301/302/305` 也在候选里。
- 详细证据（每次运行、每个候选）见 `gotcha/STATUS.md`。

### 当前到底利用哪些点

| 知识点 | 题 | 机制 |
| --- | --- | --- |
| `TryLockError` / `File::try_lock*` | `03-269`、`03-306`、`03-335`、`03-336`、`03-337`、`03-338` | 1.89 返回 `Result<(), TryLockError>`；模型写 `if file.try_lock()?` 或用 `Ok(true)` 匹配 `Result` |
| `RwLockWriteGuard::downgrade` + `PoisonError` | `03-279`、`03-330`、`03-332` | 1.92 的 `downgrade(guard)` 是关联函数；模型写 `guard.downgrade()`；中毒锁要 `into_inner()` |
| 运算符 trait 矩阵 | `03-008` | `Sum` 从 `std::ops` 导入（应为 `std::iter`），或漏 impl |
| `std::io::pipe` 匿名管道 | `03-330` | 模型若不熟悉 `PipeReader`/`PipeWriter` 会编译失败 |
| `std::task::Wake` / `Waker` | `03-332` | `wake_by_ref` 必须是 `self: &Arc<Self>`，写成 `&self` 报 `E0053` |
| Windows `OpenOptionsExt::share_mode` | `03-335` | `share_mode(0)` 才能独占共享模式 |
| `AtomicUsize::try_update` | `03-336` | `Ok(旧值)` / `Err(当前值)` 语义 |
| `TryFrom` 校验 + derive 契约 | `03-337` | `start > end` 必须 `Err`；类型要 `Debug + PartialEq + Eq` |
| 迭代器 trait 矩阵 | `03-338` | `Iterator` + `DoubleEnded` + `ExactSize` + `Fused` 必须同时实现 |

**已试过但当前模型不再翻车的知识点（保留在候选里）：**

| 知识点 | 题 | 结果 |
| --- | --- | --- |
| `FileTimes` / `File::set_times` | `03-154`、`03-277`、`03-287` | PASS |
| 零初始化分配 `Arc/Rc::new_zeroed*` | `03-281`、`03-288`、`03-292` | PASS / 网关 500 |
| 地址语义、`retain_back`、`LazyCell::get` | `03-256`、`03-257`、`03-260`、`03-266` | PASS |
| `Box::take`、`Peekable::next_if_map`、`NumBuffer` | `03-254`、`03-255`、`03-283` | 网关 851 秒 500（`API_ERROR`） |
| 更多锁/RwLock 变体 | `03-275`、`03-301`、`03-302`、`03-305` | 128k 下 PASS 或 1/3 |

### 题目格式

```text
tasks/03-xxx/
  prompt.md        # 给模型看的题面
  Cargo.toml       # 包名固定为 task；rust-version = "1.91"/"1.92"/"1.98"/"1.100"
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
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-008-vec2-operator-matrix `
    ..\..\gotcha\tasks\03-008-vec2-operator-matrix\src\lib.rs

# 基线直出（一次直出、不重试、无 tools）
$env:MIMO_API_KEY  = "..."
$env:MIMO_BASE_URL = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1"
# $env:MIMO_PROXY = "http://127.0.0.1:7897"   # 直连超时再加
# $env:MIMO_MAX_TOKENS = "131072"             # 默认 128k；none/0 表示不传
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-008-vec2-operator-matrix --runs 3

# 10 题自检
powershell -ExecutionPolicy Bypass -File .\check_a.ps1

# 新候选批量采样（03-254 … 03-289，先每题 1 次）
powershell -ExecutionPolicy Bypass -File .\sample_new.ps1
```

`baseline` 的请求体只有 `messages / temperature / thinking / max_tokens`，
**没有 tools，不会联网搜索**；system prompt 是「你是 Rust 程序员，只输出 lib.rs」。
API key 只从环境变量读取，**不要提交**。

## 关键结论（写报告/答辩可以直接用）

1. 官方基线：`mimo-v2.6-pro`、`temperature = 1`、`thinking = enabled`；
   助教新口径：reasoning/output 预算用 **128k**（`131072`），
   baseline 单次执行上限 **20 分钟**（`MIMO_HTTP_TIMEOUT_SECS=1200`）。
2. 模型自报知识截止 **2025-06-30**（不是官方文档写的 2024-12）；
   1.88 及以前的 std API 它基本都会，1.89 的 `TryLockError` 是少数稳定点。
   工具链现已升级到 **1.100.1**，1.92–1.100 的 API 也是它的盲区，但“新 API”
   本身不等于坑，必须配合反直觉的返回类型、地址语义或状态契约。
3. 幂等/边界类题（分配次数、Unicode、NaN、size_hint）它都能过；
   2026-12-05 无 `max_tokens` 复测后，最终 10 道覆盖 **6 类知识点**：
   `TryLockError`（4 道）、`RwLockWriteGuard::downgrade` + `PoisonError`（2 道）、
   运算符 trait 矩阵（1 道）、`Box::take` 分配复用（1 道）、
   `Peekable::next_if_map`（1 道）、`NumBuffer` 零分配格式化（1 道）。
   `FileTimes`、零初始化分配、地址语义等方向在当前模型下 PASS，
   保留在 `gotcha/candidates/` 里。
4. 无 `max_tokens` 时，模型对不熟悉的新 API 会持续 thinking 很久；
   300 秒不返回就记 `TIMEOUT`（`03-254/255/283` 属于这一类），
   这不是 token 截断，也不是 API 故障。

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
