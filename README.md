# 2026rust — Rust 系统开发实践期末大作业

> 3–4 人一组，A 出题 / B Harness / C 项目。
> **A 部分的题目、正解、隐藏测试和工具已经搭好；基线实测没有完全达标，交接给组员继续。**

## 仓库结构

```text
2026rust/
├── gotcha/
│   ├── tasks/                 # 当前 A 的 10 道题（03-101 … 03-110）
│   ├── archive/               # 之前的 11 道候选（03-001 … 03-011，含 JSON 解析器）
│   ├── PLAYBOOK.md            # 从 benchmark 失分模式总结的“十种题型”
│   ├── playbook.json          # 可组合词条
│   ├── generate_task.py       # 随机组合生成高难度题草稿
│   └── README.md              # 题目格式与出题规范
├── experiments/
│   └── hard_algo/             # IOI 级难题 + 真实测试点实验场
├── final/rbench/              # 判题工具：judge + baseline
│   ├── src/bin/judge.rs
│   ├── src/bin/baseline.rs
│   ├── judge_all.ps1          # 判所有正解
│   └── check_a.ps1            # 正解 + 基线 3 次自检
├── AI_LOG/                    # 与 AI 的对话/过程记录（答辩备查）
├── HANDOFF.md                 # 交接说明（先看这个）
├── REPORT.md                  # 技术报告
└── README.md
```

## 快速开始

```powershell
cd final\rbench

# 1) 判正解（只跑 tests/ 下的隐藏测试）
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-101-as-chunks `
    ..\..\gotcha\tasks\03-101-as-chunks\src\lib.rs

# 2) 基线直出（A 验证需要 3 次）
$env:MIMO_API_KEY  = "..."
$env:MIMO_BASE_URL = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1"
# 如果直连超时，再设置代理：
# $env:MIMO_PROXY = "http://127.0.0.1:7897"
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-101-as-chunks --runs 3

# 3) 一键自检（10 题 × 3 次）
powershell -ExecutionPolicy Bypass -File .\check_a.ps1
```

`baseline` 固定使用 `mimo-v2.6-pro`、`temperature = 1`、`thinking = enabled`，
system prompt 为「你是 Rust 程序员，只输出 lib.rs」，一次直出、不重试。
请求体只有 `messages / temperature / thinking / max_tokens`，**没有 tools，不会联网搜索**。

> API key 只从环境变量 `MIMO_API_KEY` 读取，**不要写进仓库**。

## A 部分：当前 10 道题

| 编号 | 题目 | 依赖的稳定版本 | 隐藏测试抓的毛病 |
| --- | --- | --- | --- |
| 03-101 | as-chunks | `as_chunks` / `as_rchunks`（1.88） | 用 `chunks_exact` 返回类型对不上，或余数顺序写反 |
| 03-102 | vec-extract-if | `Vec::extract_if(range, filter)`（1.87/1.91） | 用旧的 `extract_if(filter)`，少 range / filter 收 `&T` |
| 03-103 | btreemap-extract-if | `BTreeMap::extract_if(range, pred)`（1.91） | 用 `retain` 返回 Vec；泛型数量写错 |
| 03-104 | file-try-lock | `File::lock/try_lock/unlock`（1.89） | 把 `TryLockError` 当 `io::Error`，或用 unsafe libc |
| 03-105 | io-pipe | `io::pipe` / `PipeReader` / `PipeWriter`（1.87） | 用 Unix-only 的 `UnixStream::pair` 或 mpsc |
| 03-106 | cell-array | `Cell::as_array_of_cells`（1.91） | 想用 unsafe 强转，或返回拷贝失去共享语义 |
| 03-107 | float-next-after | `f64::next_up` / `next_down`（1.86） | 手写位运算在 0/-0/MAX/NaN 上错 |
| 03-108 | round-ties-even | `f64::round_ties_even`（1.90） | 用 `round()`（half away），2.5 会错成 3 |
| 03-109 | hashmap-extract-if | `HashMap::extract_if`（1.88） | predicate 参数写错，或返回 Vec |
| 03-110 | disjoint-mut | `slice::get_disjoint_mut`（1.86） | 以为返回 `Option`；1.91 是 `Result<_, GetDisjointMutError>` |

覆盖概念：切片布局、惰性迭代器、集合 API、文件锁、IO、内部可变性、浮点位运算、
舍入、借用检查 —— 满足“至少 5 类”。

> 这批题需要 **rustc >= 1.91**（各题 `Cargo.toml` 写了 `rust-version = "1.91"`）。
> 如果助教机器更旧，正解会编译失败，需要提前确认。

## 出题策略与已知结论

官方基线固定为 `mimo-v2.6-pro`、`temperature = 1`、`thinking = enabled`，
调用统一用 `final/rbench` 的 `baseline`；PPT 没有规定 `max_tokens`。

实际测试发现：

1. 模型自报知识截止是 **2025-06-30**（不是官方文档写的 2024-12）。
2. 1.88 及以前的 API 它基本都知道；1.89–1.91 有时能推理出来，有时会用旧签名。
3. 在 **32768** 输出预算下，10 道新题的正解全部 PASS，基线也大多一次通过；
   只有 `03-102` 出现过“用 1.87 旧签名”的 `COMPILE_ERROR`，但再跑 3 次又全过。
4. 因此 **A 的“3 次至少 2 次翻车”目前没有稳定达标**。下一步要么按官方
   `max_tokens` 重跑，要么继续加难（组合多个新 API、或换更大的解析器/解释器题）。

`gotcha/archive/` 里保留了之前的 11 道候选（JSON 解析器、零分配稳定排序、
grapheme、线程安全注册表等），可以作为备用题。

## 出题有效性标准（来自第十一讲）

一道题算数需要同时满足：

1. 正解跑隐藏测试全绿；
2. 基线模型跑 3 次，至少 2 次翻车（`COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT`）；
3. `why.md` 讲清楚 AI 错在哪一行、踩的是哪个 Rust 概念、正确思路。

## 当前状态

- [x] 10 道题的正解：`judge` 全部 PASS
- [x] 隐藏测试反向验证：每道题手写的“典型 AI 坏实现”都能被抓
- [x] 10 道题都有 `prompt.md` / `Cargo.toml` / `src/lib.rs` / `tests/hidden.rs` / `why.md`
- [ ] 基线 3 次实测达到“至少 2 次翻车”：**未达标**（模型太强）
- [ ] 按官方 `final/rbench` 的 `max_tokens` 重跑：**待组员确认**

## 交接

先看 [`HANDOFF.md`](HANDOFF.md)。
