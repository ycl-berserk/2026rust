# 2026rust — Rust 系统开发实践期末大作业

> 3–4 人一组，A 出题 / B Harness / C 项目。
> 当前是 **A 部分定稿（2026-12-04）**：正式 10 道题全部满足“3 次里至少 2 次翻车”，
> 正解 10/10 `PASS`。失败根因只有 **2 类**：8 道 `File::try_lock*` / `TryLockError`，
> 2 道 `RwLockWriteGuard::downgrade` / `PoisonError`。
> 工具链已升级到 **1.100.1**；120+ 道候选在 `gotcha/candidates/`。
>
> **复测说明**：12-04 用用户提供的 key 复测后，旧 10 道大多不再翻车，
> 已整体换题；`FileTimes`、零初始化分配、零分配格式化这三类知识点
> 在当前模型下无法稳定翻车。完整过程见 `gotcha/MEASUREMENT-2026-12-04.md`。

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
│   ├── archive/                # 11 道更早的候选（03-001 … 03-011）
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

| 编号 | 题目 | 考点 | 基线证据 |
| --- | --- | --- | --- |
| `03-170` | lock-exclusive-bool | `try_lock` → `Result<bool, io::Error>` | PASS / C / C（2/3） |
| `03-268` | lock-busy-len | 忙闲 + 文件长度 | C / PASS / C（2/3） |
| `03-269` | lock-trio | 排他 / 共享 / `(bool,u64)` | C ×3（3/3） |
| `03-275` | lock-pair-cleanup | 双文件加锁 + 失败清理 | C / C / PASS（2/3） |
| `03-279` | recover-downgrade | 中毒写锁恢复 + 原子降级 | C / C（2/2） |
| `03-301` | lock-quad | 四种返回形状 | C ×3（3/3） |
| `03-302` | lock-all-files | 多文件加锁 + 失败全部释放 | C / C（2/2） |
| `03-304` | rwlock-poison-read | 读/写锁中毒恢复 + 降级 | C ×3（3/3） |
| `03-305` | lock-option-pair | `Option<bool>` 排他 / 共享 | C / PASS / C（2/3） |
| `03-306` | lock-both-shared | 双文件共享锁 + 失败清理 | C ×3（3/3） |

（C = `COMPILE_ERROR`；`03-279` / `03-302` 各有 1–2 次被超时误杀，不计入。）

- 正解：10/10 `PASS`（`check_a.ps1 -SkipBaseline`，2026-12-04）。
- 有效性：**10/10**，但只覆盖 **2 个失败根因**（见下）。
- 12-04 复测后移回候选的旧正式题：`03-154`、`03-176`、`03-177`、
  `03-204`、`03-210`、`03-212`、`03-290`、`03-292`、`03-294`。
- 详细证据（每次运行、每个候选）见 `gotcha/STATUS.md`。

### 当前到底利用哪些点

**只有 2 个失败根因有当前模型的 2/3 证据：**

| 根因 | 题 | 机制 |
| --- | --- | --- |
| `TryLockError` | `03-170`、`03-268`、`03-269`、`03-275`、`03-301`、`03-302`、`03-305`、`03-306` | 1.89 的 `File::try_lock*` 返回 `Result<(), TryLockError>`；模型写成 `if file.try_lock()?`、或用 `Ok(true)/Ok(false)` 去匹配 `Result`，直接编译失败 |
| 锁降级 + 中毒恢复 | `03-279`、`03-304` | 1.92 的 `RwLockWriteGuard::downgrade(guard)` 是关联函数；模型写成 `guard.downgrade()`，同时还要正确处理 `PoisonError` |

**已试过但当前模型不再翻车的知识点（保留在候选里）：**

| 知识点 | 题 | 结果 |
| --- | --- | --- |
| `FileTimes` / `File::set_times` | `03-154`、`03-277`、`03-287` | 3/3 PASS 或 1/1 PASS |
| 零初始化分配 `Arc/Rc::new_zeroed*` | `03-281`、`03-288`、`03-292` | PASS / 截断 |
| 零分配格式化 `fmt::from_fn` / `NumBuffer` | `03-283`、`03-289`、`03-294` | 网关 500 / 挂起 / 1 次翻车 |
| 地址语义、分配复用、惰性副作用、失败回退 | `03-254` … `03-266` | 多数 PASS，少数挂起 |

也就是说：5 个知识点里只有 2 个在当前模型上还能稳定翻车。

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
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-301-lock-quad `
    ..\..\gotcha\tasks\03-301-lock-quad\src\lib.rs

# 基线直出（一次直出、不重试、无 tools）
$env:MIMO_API_KEY  = "..."
$env:MIMO_BASE_URL = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1"
# $env:MIMO_PROXY = "http://127.0.0.1:7897"   # 直连超时再加
# $env:MIMO_MAX_TOKENS = "8192"               # 可选；默认不传，使用模型/网关上限
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-301-lock-quad --runs 3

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
   PPT 没规定 `max_tokens`，`rbench` 默认**不传**，可用 `MIMO_MAX_TOKENS`
   显式设回 8k/16k/32k。无上限时模型可能生成 10 分钟以上甚至不返回。
2. 模型自报知识截止 **2025-06-30**（不是官方文档写的 2024-12）；
   1.88 及以前的 std API 它基本都会，1.89 的 `TryLockError` 是少数稳定点。
   工具链现已升级到 **1.100.1**，1.92–1.100 的 API 也是它的盲区，但“新 API”
   本身不等于坑，必须配合反直觉的返回类型、地址语义或状态契约。
3. 幂等/边界类题（分配次数、Unicode、NaN、size_hint）它都能过；
   2026-12-04 用用户 key 复测后，**只有 2 个根因还能稳定翻车**：
   `TryLockError`（8 道）和 `RwLockWriteGuard::downgrade` + `PoisonError`（2 道）。
   `FileTimes`、零初始化分配、零分配格式化、地址语义、分配复用等方向
   在当前模型下都 PASS 或拿不到有效样本（网关 500 / thinking 截断），
   保留在 `gotcha/candidates/` 里。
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
