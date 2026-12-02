# A 部分交接说明

> 更新：2026-12-02，阶段性节点。
> 先看 `gotcha/STATUS.md`（逐题证据），本文件只讲“现在有什么、怎么跑、还差什么”。

## 一句话状态

- **正式 10 道题已定稿**：题面、正解、隐藏测试、`why.md` 齐全，正解 10/10 `PASS`。
- 正式题中 `03-122` 达标，`03-112` 待补 1 次。候选 `03-154` 的三次正式基线全部失败，可供换入。
- 其余 8 道题本身没问题，但当前 `mimo-v2.6-pro` 太强，1 次或 3 次都过；
  继续用它们做 B 的 Harness 基准可以，但报告里要区分“题容易”和“Harness 有效”。
- 工具、候选池、实验数据都已整理，B/C 可以并行开始。

## 正式 10 道题（`gotcha/tasks/`）

| 编号 | 题目 | 概念 | 正解 | 基线 | 结论 |
| --- | --- | --- | --- | --- | --- |
| 03-101 | as-chunks | 切片布局、零分配 | PASS | 1/1 PASS | 未达标 |
| 03-102 | vec-extract-if | `Vec::extract_if` 新签名 | PASS | 3/3 PASS | 未达标 |
| 03-103 | btreemap-extract-if | `BTreeMap::extract_if` | PASS | 1/1 PASS | 未达标 |
| 03-105 | io-pipe | 跨平台 IO、线程 | PASS | 1/1 PASS | 未达标 |
| 03-106 | cell-array | 内部可变性、零拷贝 | PASS | 1/1 PASS | 未达标 |
| 03-107 | float-next-after | IEEE-754、位运算 | PASS | 1/1 PASS | 未达标 |
| 03-109 | hashmap-extract-if | `HashMap::extract_if` | PASS | 1/1 PASS | 未达标 |
| 03-110 | disjoint-mut | 借用检查、错误类型 | PASS | 1/1 PASS | 未达标 |
| 03-112 | sys-bundle | 文件锁 + pipe + Cell | PASS | 2/2 COMPILE_ERROR | 待补 1 次 |
| **03-122** | lock-shared | 共享锁 / 排他锁 | PASS | **2/3 COMPILE_ERROR** | **有效** |

这两道文件锁题的已知错答触发了同一个类型错误：

```text
File::try_lock* 在 1.89 返回 Result<(), std::fs::TryLockError>
题面要求包装成 Result<bool, std::io::Error>
模型直接透传，编译失败
```

详细记录：

- `gotcha/tasks/03-112-sys-bundle/ai/`：`result-run1.txt`、`result-p2-run1.txt`
- `gotcha/tasks/03-122-lock-shared/ai/`：`result-p1/f1/f2/f3-run1.txt`
- 逐题解释：各自目录下的 `why.md`

## 题目目录格式

```text
gotcha/tasks/03-xxx/
  prompt.md        # 给模型看的题面
  Cargo.toml       # 包名固定 task；rust-version = "1.91"
  src/lib.rs       # 正解
  tests/hidden.rs  # 隐藏测试（use task::...）
  why.md           # AI 错在哪、什么概念、正确思路
  ai/              # 基线作答与判定（有证据的题才有）
```

## 怎么跑

### 1. 判正解 / 任意候选

```powershell
cd final\rbench
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-112-sys-bundle `
    ..\..\gotcha\tasks\03-112-sys-bundle\src\lib.rs
```

输出最后一行是 `VERDICT: PASS / COMPILE_ERROR / TEST_FAIL / TIMEOUT / API_ERROR`。

### 2. 基线跑一次

```powershell
$env:MIMO_API_KEY  = "..."      # 只放环境变量，不要提交
$env:MIMO_BASE_URL = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1"
$env:MIMO_PROXY    = "http://127.0.0.1:7897"   # 直连超时再加
$env:MIMO_MAX_TOKENS = "8192"   # 默认 32768；8k 快，但长题会 thinking 耗尽

cd final\rbench
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-112-sys-bundle --runs 1 --tag p1
```

`--tag` 用来并行：每个进程写自己的 `ai/result-<tag>.txt`，不会互相覆盖。

### 3. 10 题自检（会重跑 baseline，耗时长）

```powershell
cd final\rbench
powershell -ExecutionPolicy Bypass -File .\check_a.ps1 -SkipBaseline   # 只判正解
powershell -ExecutionPolicy Bypass -File .\check_a.ps1                  # 正解 + 每题 3 次基线
```

结果写到 `gotcha/VALIDATION.md`。注意：它会覆盖旧的 `ai/result.txt`。

## 候选与旧题

- `gotcha/candidates/`（42 道）：供换题和复验。新加入的 `03-150` 至 `03-154` 见 [A 部分状态](gotcha/STATUS.md#benchmark-改编候选)。
  包括单点新 API、锁 + 第二概念组合、长代码组合等；多数未验证或已 PASS。
  适合做替换题、消融实验。
- `gotcha/archive/`（11 道）：第一版候选（JSON 解析器、零分配排序、grapheme、
  线程安全注册表、Formatter 等），正解和反向验证都通过，但基线大多 3/3 PASS。

## 已知问题 / 下一步

1. **8 道题未达标**：需要换更硬的题（1.89–1.91 新 API + 旧习惯），
   或按官方 `final/rbench` 的实际 `max_tokens` 重跑。
2. **网关不稳**：并发 > 2 时经常 `API_ERROR`；单请求 1–4 分钟，
   32k 长请求可能挂 20 分钟以上。跑 3×3 要有耐心。
3. **8k 预算下长题会截断**：`finish_reason=length`、`content=null`，
   这不是 Rust 概念错，不能直接算有效题。
4. **模型知识截止**：自报 `2025-06-30`，1.88 及以前 API 基本都会；
   `TryLockError` 是少数稳定点。

## B / C 从这里开始

- B：只读 `gotcha/tasks/` 这 10 道，入口见 `harness/README.md`；
  先跑 `03-112` / `03-122` 建立 Harness 基线，再跑其余 8 道看提升空间。
- C：独立 workspace，要求见 `project/README.md`，不要复用 B 的 Harness。
- 目录归属、分支、冲突点见 `COLLAB.md`。
