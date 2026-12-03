# 技术报告

> Rust 系统开发实践 · 期末大作业
> 组员与分工：待填（A：出题；B：Harness；C：项目）

## 0. 总览

| 部分 | 内容 | 状态 |
| --- | --- | --- |
| A · 出题 | 10 道题 + 隐藏测试 + 判题工具 | 题目/测试/工具完成；10/10 基线有效，已交接 |
| B · 解题 | 自动解题 Harness | 待讨论 |
| C · 项目 | 独立 workspace 项目 | 待讨论 |

## 1. A 部分：出题

### 1.1 目标

按第十一讲的标准，出 10 道“基线模型做不对”的 Rust 题。每道题必须：

1. 正解跑隐藏测试全绿；
2. 基线模型（`mimo-v2.6-pro`，`temperature = 1`，`thinking = enabled`）跑 3 次，
   至少 2 次翻车；
3. `why.md` 讲清楚 AI 错在哪一行、踩了什么 Rust 概念、正确思路。

### 1.2 当前 10 道题

| 编号 | 题目 | 考点 | 依赖的稳定版本 | 基线 |
| --- | --- | --- | --- | --- |
| `03-170` | lock-exclusive-bool | `try_lock` → `Result<bool, io::Error>` | `File::try_lock`（1.89） | 3/3 `COMPILE_ERROR` |
| `03-176` | lock-len-exclusive | 排他锁 + 读取长度 | 同上 | 3/3 `COMPILE_ERROR` |
| `03-177` | lock-truncate | 排他锁 + 清空文件 | 同上 | 3/3 `COMPILE_ERROR` |
| `03-204` | lock-is-busy | 忙闲判断 | 同上 | 3/3 `COMPILE_ERROR` |
| `03-210` | lock-busy-option | 返回 `Option<bool>` | 同上 | 3/3 `COMPILE_ERROR` |
| `03-212` | lock-busy-tuple | 返回 `(bool, u64)` | 同上 | 3/4 有效样本翻车 |
| `03-154` | copy-file-times | `FileTimes` / `File::set_times` | 1.75/1.91 `FileTimes` | 4 次 `TEST_FAIL` |
| `03-290` | rwlock-downgrade | 写锁原子降级 | `RwLockWriteGuard::downgrade`（1.92） | 3/3 翻车 |
| `03-292` | arc-zeroed-uninit | 单次零初始化分配 | `Arc<[T]>::new_zeroed_slice` / `Rc::new_zeroed`（1.92） | 2/2 有效样本翻车 |
| `03-294` | fmt-from-fn-numbuf | 零分配格式化 | `fmt::from_fn`（1.93）/ `NumBuffer`（1.98） | 2/2 有效样本翻车 |

正式题只保留这 10 道，全部有效；其余 100+ 道实验题在 `gotcha/candidates/`，
11 道旧候选在 `gotcha/archive/`。最终 10 道覆盖 **5 个独立失败根因**：
`TryLockError`（6 道）、`FileTimes`（1 道）、
`RwLockWriteGuard::downgrade`（1 道）、`Arc/Rc::new_zeroed*`（1 道）、
`fmt::from_fn` / `NumBuffer`（1 道）。`03-112/122/197` 仍有效但证据较弱，
已移回 `candidates/`。

出题红线：题面不矛盾、不故意漏信息、不要求 `unsafe`、只测题面写了的、
外部 crate 锁版本（本批全部只用 std）。

### 1.3 隐藏测试的武器

1. **精确返回类型**：`Result<bool, io::Error>`、`Option<bool>`、
   `&'static str`、`(bool, u64)` 等，直接透传 `Result<(), TryLockError>`
   会编译失败。
2. **双句柄行为**：一个句柄持锁，另一个必须返回“忙”；解锁后必须恢复。
3. **语义方向**：`Ok(())` 是“拿到锁/空闲”，`WouldBlock` 是“忙”；
   隐藏测试同时覆盖忙、闲、解锁后三种状态。
4. **错误分支**：`TryLockError::WouldBlock` 和 `TryLockError::Error(e)`
   必须分别处理，不能用 `.kind()` 混过去。
5. **独立业务规则**：长度、清空、双文件、字符串、元组等，防止模型只背一个模板。

### 1.4 离线验证

- 正解：10/10 `PASS`（`judge` / `check_a.ps1 -SkipBaseline`）。
- 反向验证：正式 10 道都直接使用基线真实错答；`judge` 能抓住：
  - `COMPILE_ERROR`：`file.try_lock()` 直接返回、`if !file.try_lock()?`、
    对 `TryLockError` 调 `.kind()`、编造 `TryLockResult`；
  - `TEST_FAIL`：忙/闲字符串写反、忙时返回 `(true, len)` 而不是 `(true, 0)`。
- 这一步证明隐藏测试不是“正解能过、错解也能过”。

### 1.5 基线实测与结论

官方口径（PPT）：`mimo-v2.6-pro`、`temperature = 1`、`thinking = enabled`，
统一用 `final/rbench` 的 `baseline`；**PPT 没有规定 `max_tokens`**。
我们默认用 32768，快速筛选时用 8192（可通过 `MIMO_MAX_TOKENS` 覆盖）。

实际结果：

- 模型自报知识截止 **2025-06-30**（不是官方文档写的 2024-12）；
- 先广泛试了 1.89–1.91 的新 API：`checked_sub_signed`、
  `floor_char_boundary`、`payload_as_str`、`carrying_*`、
  `Duration::from_hours`、`BTreeSet::extract_if`、`PathBuf`/`CStr` 比较，
  模型大多能自己推出来；
- 最稳定的一类是 **1.89 的 `File::try_lock*` 返回 `TryLockError`**，
  模型仍按旧的 `bool` / `io::Result<bool>` / `io::Error` 习惯写；
- 队友 PR 又找到 3 个稳定点：1.92 的 `RwLockWriteGuard::downgrade`
  （写成 `guard.downgrade()`）、1.92 的 `Arc<[T]>::new_zeroed_slice`
  （写到 `Arc<u64>` 上）、1.93/1.98 的 `fmt::from_fn` / `NumBuffer`
  （编造 `FromFn::new`、`as_str` 等）；
- 最终 10 道 = 6 道锁题 + `FileTimes` + 上述 3 道，覆盖 5 个独立根因，
  全部满足“3 次里至少 2 次翻车”；
- 8k 预算下长题会把 token 全花在 thinking 上（`finish_reason=length`、
  `content=null`），这属于预算耗尽，不计为概念级翻车。

结论：题目和测试是有效的。当前模型对“新 API 本身”很强，但对
“新契约 + 旧调用习惯”的错位很脆弱：错误类型、关联函数归属、
单次分配契约、零分配格式化都能稳定让它翻车。

### 1.6 AI 错因分析

每道题的详细分析见 `gotcha/tasks/03-xxx/why.md`。正式 10 道的共性很集中：

1. **新错误类型**：`File::try_lock*` 返回 `Result<(), TryLockError>`，
   模型当成 `Result<bool, io::Error>`、`bool` 或 `io::Error`；
2. **错误分支混用**：对 `TryLockError` 调 `.kind()`，或编造
   `std::fs::TryLockResult`；
3. **`?` 的误用**：`if !file.try_lock()?`、`let acquired = file.try_lock()?`，
   把成功值 `()` 当 `bool`；
4. **业务语义**：忙/闲字符串写反、忙时返回真实长度而不是 `0`；
5. **关联函数误当方法**：`RwLockWriteGuard::downgrade(guard)` 被写成
   `guard.downgrade()`，或模型误判“std 不支持降级”而写 `unimplemented!()`；
6. **DST 关联函数归属**：`Arc<[T]>::new_zeroed_slice` 被写到 `Arc<u64>` 上；
7. **编造不存在的格式化 API**：`FromFn::new`、`NumBuffer::clear/as_str/
   as_mut_bytes`。

这也解释了为什么 1.91–1.98 的新 API 单点题大多 PASS：
模型能按题面推出行为，但一旦旧经验（`fs2` / `flock` / `parking_lot` /
`itoa`）和新契约冲突，它就会“自信地写错”。

### 1.7 备选题

- `gotcha/candidates/`：100+ 道实验题，按“单点新 API / 锁 + 第二概念 /
  长代码组合 / 锁返回形状 / 队友 benchmark 改编 / 分配与地址语义”分组，
  可做替换和消融实验；状态见 `gotcha/STATUS.md`。
- `gotcha/archive/`：11 道更早的候选：
  - `03-011-json-parser`：完整递归下降 + 精确字节错误偏移；
  - `03-006-stable-partition-no-alloc`：稳定原地划分 + 稳定排序、零分配；
  - `03-004-reentrant-registry`：`Send + Sync` + 锁外回调 + 重入；
  - `03-005-grapheme-prefix`：CRLF / 组合符 / ZWJ / 区域指示符；
  - `03-002-money-display-flags`：`Formatter` flag + 千分位 + 符号零填充。

### 1.8 交接

- 先看 `HANDOFF.md` 和 `gotcha/STATUS.md`；
- 用官方 `final/rbench` 确认 `max_tokens` / 模型版本；
- 对 3/3 全过的题，从 `gotcha/candidates/` / `gotcha/archive/` 换题，
  或组合多个 1.89–1.91 新 API；
- 每题先 `judge` 正解全绿，再 `baseline --runs 3 --tag ...`；
- `why.md` 的“基线实测”按最终 3 次结果补。

## 2. B 部分：Harness（待填）

## 3. C 部分：项目（待填）

## 4. 分工（待填）

| 成员 | 负责 |
| --- | --- |
| | |
