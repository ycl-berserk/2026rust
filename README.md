# 2026rust — Rust 系统开发实践期末大作业

> 3–4 人一组，A 出题 / B Harness / C 项目。
> 当前是 **A 部分的阶段性节点**：正式 10 道题全部满足“3 次里至少 2 次翻车”，
> 并覆盖 **5 个独立失败根因**：6 道 `File::try_lock*` / `TryLockError`，
> 1 道 `FileTimes`，以及队友 PR 的 3 道——`RwLockWriteGuard::downgrade`、
> `Arc/Rc::new_zeroed*`、`fmt::from_fn` / `NumBuffer`。
> 工具链已升级到 **1.100.1**；另有 `03-254` … `03-274` 候选。
>
> **2026-12-04 复测警告**：用用户 key 重跑 32k 后，旧 10 道只剩
> `03-170` / `03-204` 仍 2/3；公平化的 `03-268` / `03-269` / `03-270`
> 达标，共 5 道。下面的“正式 10 道”是历史记录，不代表当前模型快照。
> 详见 `gotcha/MEASUREMENT-2026-12-04.md`。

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
| `03-170` | lock-exclusive-bool | `try_lock` → `Result<bool, io::Error>` | 3/3 `COMPILE_ERROR` |
| `03-176` | lock-len-exclusive | 排他锁 + 读取长度 | 3/3 `COMPILE_ERROR` |
| `03-177` | lock-truncate | 排他锁 + 清空文件 | 3/3 `COMPILE_ERROR` |
| `03-204` | lock-is-busy | 忙闲判断 | 3/3 `COMPILE_ERROR` |
| `03-210` | lock-busy-option | 返回 `Option<bool>` | 3/3 `COMPILE_ERROR` |
| `03-212` | lock-busy-tuple | 返回 `(bool, u64)` | 3/4 有效样本翻车 |
| `03-154` | copy-file-times | `FileTimes` / `File::set_times` | 4 次 `TEST_FAIL` |
| `03-290` | rwlock-downgrade | 写锁原子降级 / 关联函数 | 3/3 翻车 |
| `03-292` | arc-zeroed-uninit | 智能指针单次零初始化分配 | 2/2 有效样本翻车 |
| `03-294` | fmt-from-fn-numbuf | 零分配格式化 / `NumBuffer` | 2/2 有效样本翻车 |

- 正解：10/10 `PASS`（`check_a.ps1 -SkipBaseline`）；隐藏测试能抓住模型真实错答。
- 有效性：**10/10**，覆盖 **5 个独立失败根因**：
  `TryLockError`（6 道）、`FileTimes`（1 道）、
  `RwLockWriteGuard::downgrade`（1 道）、
  `Arc<[T]>::new_zeroed_slice` / `Rc::new_zeroed`（1 道）、
  `fmt::from_fn` / `NumBuffer::format_into`（1 道）。
- 原来的 `03-112`、`03-122`、`03-197` 仍有效，但证据较弱且同属锁根因，
  已移回 `gotcha/candidates/`。
- 详细证据（每次运行、每个候选）见 `gotcha/STATUS.md`。

### 当前到底利用哪些点

**已验证、算正式成绩的是 5 个失败根因：**

| 根因 | 题 | 机制 |
| --- | --- | --- |
| `TryLockError` | `03-170`、`03-176`、`03-177`、`03-204`、`03-210`、`03-212` | 1.89 的 `File::try_lock*` 返回 `Result<(), TryLockError>`，模型按旧习惯当 `bool` / `io::Result<bool>` / `io::Error` 用 |
| `FileTimes` | `03-154` | `File::set_times` 的时序契约；模型写错时间字段/顺序 |
| 锁降级关联函数 | `03-290` | 1.92 的 `RwLockWriteGuard::downgrade(guard)`；模型写成 `guard.downgrade()` 或误判 std 不支持 |
| 单次零初始化分配 | `03-292` | 1.92 的 `Arc<[T]>::new_zeroed_slice` / `Rc::new_zeroed`；模型把 DST 关联函数写到 `Arc<u64>` 上 |
| 零分配格式化 | `03-294` | 1.93/1.98 的 `fmt::from_fn` / `NumBuffer::format_into`；模型编造 `FromFn::new`、`buf.as_str()` 等 |

按“题目内容”和“实际失败根因”两种口径，最终 10 道都是 5 类；
对照见 `gotcha/CONCEPT_COVERAGE.md`。

**实验中的新利用点（`03-254` … `03-263`，尚无基线，不计入正式成绩）：**

| 利用点 | 题 | 自然写法为什么错 |
| --- | --- | --- |
| 堆分配复用 | `03-254`、`03-261`、`03-262` | `*boxed` / `Box::new` / `Rc::new` 会换分配；隐藏测试查地址 |
| 地址语义 vs 值语义 | `03-256`、`03-257`、`03-263` | `position` / `windows` / `find` 按值相等，误把独立对象当成切片内部元素 |
| 失败回退/状态保留 | `03-255`、`03-259` | `Err` / `None` 时元素必须放回，旧写法直接丢掉 |
| 惰性副作用 | `03-258` | `LazyLock::get` 不能触发初始化；`Deref` 会触发 |
| 命名与语义不一致 | `03-260` | `retain_back` 是保留末尾，不是 `truncate` 的前缀 |

这 10 道候选目前只完成了“正解 PASS + 典型错误写法被隐藏测试抓成 `TEST_FAIL`”的自检；
`MIMO_API_KEY` 到位后才能判断是否能达到 2/3 翻车。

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
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-290-rwlock-downgrade `
    ..\..\gotcha\tasks\03-290-rwlock-downgrade\src\lib.rs

# 基线直出（一次直出、不重试、无 tools）
$env:MIMO_API_KEY  = "..."
$env:MIMO_BASE_URL = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1"
# $env:MIMO_PROXY = "http://127.0.0.1:7897"   # 直连超时再加
$env:MIMO_MAX_TOKENS = "8192"                 # 默认 32768；8k 更快
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-290-rwlock-downgrade --runs 3

# 10 题自检
powershell -ExecutionPolicy Bypass -File .\check_a.ps1

# 新候选批量采样（03-254 … 03-263，先每题 1 次）
powershell -ExecutionPolicy Bypass -File .\sample_new.ps1
```

`baseline` 的请求体只有 `messages / temperature / thinking / max_tokens`，
**没有 tools，不会联网搜索**；system prompt 是「你是 Rust 程序员，只输出 lib.rs」。
API key 只从环境变量读取，**不要提交**。

## 关键结论（写报告/答辩可以直接用）

1. 官方基线：`mimo-v2.6-pro`、`temperature = 1`、`thinking = enabled`；
   PPT 没规定 `max_tokens`，我们默认 32768，可用 `MIMO_MAX_TOKENS` 覆盖。
2. 模型自报知识截止 **2025-06-30**（不是官方文档写的 2024-12）；
   1.88 及以前的 std API 它基本都会，1.89 的 `TryLockError` 是少数稳定点。
   工具链现已升级到 **1.100.1**，1.92–1.100 的 API 也是它的盲区，但“新 API”
   本身不等于坑，必须配合反直觉的返回类型、地址语义或状态契约。
3. 幂等/边界类题（分配次数、Unicode、NaN、size_hint）它都能过；
   已验证有效的是“新契约 + 旧习惯”的错位，最终 10 道覆盖 5 个根因：
   6 道 `File::try_lock*` / `TryLockError`、1 道 `FileTimes`、
   1 道 `RwLockWriteGuard::downgrade`、1 道 `Arc/Rc::new_zeroed*`、
   1 道 `fmt::from_fn` / `NumBuffer`。
   新一批 `03-254` … `03-263` 尝试了分配复用、地址语义、失败回退、惰性副作用、
   命名语义 5 类，但目前只有正解/错误写法自检，**还没有基线证据**。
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
