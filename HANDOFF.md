# 交接说明（A 部分）

## 一句话结论

**A 的题目、正解、隐藏测试、judge/baseline 工具都已完成并验证；**
**但基线模型太强，按 32768 输出预算跑，“3 次至少 2 次翻车”没有稳定达标。**
后续需要组员按官方 `final/rbench` 的口径重跑，或继续加难。

## 官方口径（PPT）

- 基线模型固定：`mimo-v2.6-pro`
- `temperature = 1`，`thinking = enabled`
- 调用统一用 `final/rbench` 里的 `baseline` 工具
- PPT **没有规定 `max_tokens`**；我们本地默认用了 32768

## 已完成

- 10 道题：`gotcha/tasks/03-101` … `03-110`
  - `prompt.md`、`Cargo.toml`、`src/lib.rs`、`tests/hidden.rs`、`why.md` 齐全
  - 正解全部 `judge` PASS
  - 每题都手写了一份“典型 AI 坏实现”，隐藏测试能抓住
- 判题工具：`final/rbench`
  - `judge`：复制题目到临时目录，只跑 `tests/*.rs`
  - `baseline`：读 `prompt.md`，直出一次模型，抠代码块、跑隐藏测试、写 `ai/`
  - `judge_all.ps1` / `check_a.ps1` / `run_all.ps1`
- 备用题：`gotcha/archive/03-001` … `03-011`
  - 包括 JSON 解析器、零分配稳定排序、grapheme、线程安全注册表、Formatter 等
- 记录：`AI_LOG/`、`REPORT.md`

## 未完成 / 风险

- **A 的有效性门槛未达标**：10 道新题基线大多一次通过；`03-102` 出现过一次
  “用 1.87 旧 `extract_if` 签名”的 `COMPILE_ERROR`，但 3 次重跑又全过。
- `why.md` 的“基线实测”部分需要按最终 3 次结果补。
- 题目依赖 **rustc >= 1.91**；助教机器如果更旧，正解会编译失败，需要先确认。
- 本地网关是临时地址，可能需要代理；不要提交 API key。

## 环境变量

```powershell
$env:MIMO_API_KEY  = "..."                                      # 必填，不要提交
$env:MIMO_BASE_URL = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1" # 当前可用网关
$env:MIMO_PROXY    = "http://127.0.0.1:7897"                    # 直连超时时用
$env:MIMO_MODEL    = "mimo-v2.6-pro"                            # 默认就是它
```

`baseline` 的请求体只有 `messages / temperature / thinking / max_tokens`，
**没有 tools，不会联网搜索**；system prompt 是「你是 Rust 程序员，只输出 lib.rs」。

## 怎么跑

```powershell
cd final\rbench

# 单题正解
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-101-as-chunks `
    ..\..\gotcha\tasks\03-101-as-chunks\src\lib.rs

# 单题基线 3 次
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-101-as-chunks --runs 3

# 10 题自检（正解 + 基线 3 次）
powershell -ExecutionPolicy Bypass -File .\check_a.ps1
```

结果写到每道题的 `ai/`：

- `ai/attempt.rs`、`ai/attempt-runN.rs`
- `ai/result.txt`、`ai/result-runN.txt`

`check_a.ps1` 会生成 `gotcha/VALIDATION.md`，并统计每题是否“≥2 次翻车”。

## 建议的下一步

1. **先拿官方 `final/rbench`，确认它的 `max_tokens` 和模型版本**。
   - 如果官方用 4k/8k，直接按官方预算跑；很多题会因“思考把预算吃光”而失败。
   - 如果官方也是 32k，就需要继续加难。
2. 对 3/3 全过的题，优先从 `gotcha/archive/` 里换更硬的题：
   - `03-011-json-parser`（递归下降 + 精确错误偏移）
   - `03-006-stable-partition-no-alloc`（稳定原地划分 + 稳定排序 + 零分配）
   - `03-004-reentrant-registry`（Send+Sync + 锁外回调 + 重入）
   - `03-005-grapheme-prefix`（CRLF/ZWJ/区域指示符）
3. 如果还想走“避开训练集”的路线：模型自报截止 **2025-06-30**，
   真正有效的是 **1.89–1.91** 的 API，尤其是“旧 API 改了签名/返回类型”：
   - `Vec::extract_if(range, filter)`（1.91 改签名）
   - `BTreeMap::extract_if(range, pred)`（1.91）
   - `File::try_lock` → `TryLockError`（1.89）
   - `slice::get_disjoint_mut` → `Result<_, GetDisjointMutError>`（1.91）
4. 可以把多个新 API 组合进同一道题（例如一个 lib.rs 里同时要求
   `as_chunks` + `extract_if` + `get_disjoint_mut`），提高“一次写错一个”的概率。
5. 每改一道题，先跑 `judge` 确保正解全绿，再跑 `baseline --runs 3`。

## 不要做的事

- 不要把 API key 写进 `prompt.md`、`Cargo.toml`、`README.md` 或任何提交文件。
- 不要为了翻车而写“题面没说的隐藏测试”；隐藏测试只能测 `prompt.md` 写了的。
- 不要用 `unsafe` 或外部 crate 绕过题面限制（除非题面明确允许并锁版本）。
