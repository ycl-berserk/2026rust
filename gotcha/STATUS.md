# A 部分状态（2026-12-02 里程碑）

> 判定规则：正解隐藏测试全绿；基线 3 次里至少 2 次 `COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT`。
> 本文件只记录**已经跑出来的结果**；没跑满 3 次的一律标“待验证”。

## 正式 10 道（`gotcha/tasks/`，B 组按这 10 道开发 Harness）

| 编号 | 题目 | 概念 | 正解 | 基线结果 | 状态 |
| --- | --- | --- | --- | --- | --- |
| 03-101 | as-chunks | 切片 / `as_chunks` | PASS | 1/1 PASS | 未达标 |
| 03-102 | vec-extract-if | `Vec::extract_if` 新签名 | PASS | 3/3 PASS | 未达标 |
| 03-103 | btreemap-extract-if | `BTreeMap::extract_if` | PASS | 1/1 PASS | 未达标 |
| 03-105 | io-pipe | `io::pipe` 新类型 | PASS | 1/1 PASS | 未达标 |
| 03-106 | cell-array | `Cell::as_array_of_cells` | PASS | 1/1 PASS | 未达标 |
| 03-107 | float-next-after | `f64::next_up/down` | PASS | 1/1 PASS | 未达标 |
| 03-109 | hashmap-extract-if | `HashMap::extract_if` | PASS | 1/1 PASS | 未达标 |
| 03-110 | disjoint-mut | `get_disjoint_mut` | PASS | 1/1 PASS | 未达标 |
| 03-112 | sys-bundle | 文件锁 + pipe + Cell | PASS | 2/2 COMPILE_ERROR | 待补 1 次 |
| **03-122** | lock-shared | 共享锁 / 排他锁 | PASS | **前 3 次 2 次 COMPILE_ERROR** | **有效** |

**正式题中已达标 1 道。** 候选 `03-154` 另有三次正式失败记录，待确认是否换入。

- `03-112`：模型把 `file.try_lock()` 直接当 `Result<bool, io::Error>` 返回；
  实际是 `Result<(), std::fs::TryLockError>`。2 次独立样本均 `COMPILE_ERROR`；
  第 3 次（p1，32k）被网关长时间挂起后手动终止，不计入。
- `03-122`：同样的 `TryLockError` 类型错（`try_lock_shared` / `try_lock`）。
  4 个样本：p1 编译错、f1 PASS、f2 编译错、f3 PASS；按前 3 次算 2/3。

其余 8 道：正解和隐藏测试都是好的，但基线大多一次就过；
需要换更难的题、或按官方 `final/rbench` 的实际 `max_tokens` 重跑。

## Benchmark 改编候选

五道参考解在 Windows Rust 1.91 通过全部 21 个隐藏测试。题目保存在 `gotcha/candidates/`，每题的 `why.md` 和 `ai/` 记录题源、错因与判定。

| 编号 | 题目 | MiMo 结果 |
| --- | --- | --- |
| [03-150](candidates/03-150-field-accessors/why.md) | 字段访问宏 | 3 次 `API_ERROR`，待验证 |
| [03-151](candidates/03-151-scoped-dispatcher/why.md) | 线程局部分发器 | 初筛 `PASS` |
| [03-152](candidates/03-152-cli-usage-contract/why.md) | 参数解析与帮助文本 | 初筛 `TEST_FAIL`，课程基线复验连续 2 次 `PASS` |
| [03-153](candidates/03-153-range-assign-min/why.md) | 区间更新与最小值 | 3 次 `API_ERROR`，待验证 |
| [03-154](candidates/03-154-copy-file-times/why.md) | 复制文件及时间戳 | 课程基线 3 次 `TEST_FAIL`，达标候选 |

正式复验使用 `mimo-v2.6-pro`、temperature 1、开启 thinking 和 32768 token 上限。网关错误未计入成功完成的基线次数。

## 早期候选（`gotcha/candidates/`，37 道）

这些是实验过程中保留的题，**不进入正式 10 道**，可作为替换/研究材料：

- **03-111 / 03-115**：组合题，基线 3/3 PASS。
- **03-113 / 03-114**：长组合题；8k 预算下模型把 token 全花在 thinking 上，
  `content=null`（`finish_reason=length`），没有产出代码。32k 未验证。
- **03-117 / 03-118 / 03-119 / 03-121 / 03-123**：单点新 API，基线 1/1 PASS。
- **03-124**：owned `Waker`；3 次里 1 次 `COMPILE_ERROR`（`Waker::noop()` 返回 `&Waker`），不够稳。
- **03-130**：锁 + Waker + TypeId；1/1 PASS。
- **03-131 / 03-132 / 03-133**：锁 + 其它概念；样本因网关 `API_ERROR` 没跑成，未验证。
- **03-134 … 03-149**：锁 + 各种第二概念（JSON / Money / grapheme / LRU / config / registry /
  stable sort / dedup / BTreeMap / Cell / ErrorKind / path / Waker），**未验证**。
- **03-104 / 03-108 / 03-120 / 03-126 / 03-127 / 03-128 / 03-129**：早期单点/组合题，未验证或 PASS。

完整目录：

```powershell
Get-ChildItem gotcha\candidates -Directory | Select-Object -ExpandProperty Name
```

## 旧题（`gotcha/archive/`，11 道）

`03-001` … `03-011`：第一版和第二版候选，包含 JSON 解析器、零分配稳定排序、
grapheme、线程安全注册表、Formatter、Vec2 运算符矩阵等。
它们都通过了正解和反向验证，但基线大多 3/3 PASS，所以只作参考。

## 结论

- **能拿出来讲“AI 真的踩了 Rust 概念”的：03-112、03-122。**
- 当前 `mimo-v2.6-pro`（自报知识截止 2025-06-30）对 1.88 及以前的 API、
  边界条件、零分配、Unicode 等都很强；1.89–1.91 的 `TryLockError` 是少数稳定点。
- 网关并发一多就 `API_ERROR`，单请求也可能 1–4 分钟；
  大规模 3×3 验证很慢。
