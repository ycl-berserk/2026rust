# A 部分状态（2026-12-03 里程碑）

> 判定规则：正解隐藏测试全绿；基线 3 次里至少 2 次
> `COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT`。
> `API_ERROR` / 预算耗尽（`finish_reason=length`、`content=null`）不计入翻车。
>
> **概念覆盖**：最终 10 道按“任务内容”和“实际失败根因”都覆盖 5 类
> （`TryLockError`、`FileTimes`、`RwLockWriteGuard::downgrade`、
> `Arc<[T]>::new_zeroed_slice` / `Rc::new_zeroed`、`fmt::from_fn` / `NumBuffer`）。
> 详见 `CONCEPT_COVERAGE.md`。
>
> **2026-12-04 复测警告**：用用户提供的 key 重跑 32k 后，旧 10 道只有
> `03-170` / `03-204` 仍满足 2/3；公平化的 `03-268` / `03-269` / `03-270`
> 达标，共 5 道。下方“正式 10 道”是历史记录，**不代表当前模型快照**。
> 详见 `MEASUREMENT-2026-12-04.md`。

## 正式 10 道（`gotcha/tasks/`，2026-12-03 定稿）

| 编号 | 题目 | 考点 | 正解 | 基线证据 | 状态 |
| --- | --- | --- | --- | --- | --- |
| `03-170` | lock-exclusive-bool | `try_lock` → `Result<bool, io::Error>` | PASS | 3/3 `COMPILE_ERROR` | 有效 |
| `03-176` | lock-len-exclusive | 排他锁 + 读取长度 | PASS | 3/3 `COMPILE_ERROR` | 有效 |
| `03-177` | lock-truncate | 排他锁 + 清空文件 | PASS | 3/3 `COMPILE_ERROR` | 有效 |
| `03-204` | lock-is-busy | 忙闲判断 | PASS | 3/3 `COMPILE_ERROR` | 有效 |
| `03-210` | lock-busy-option | 返回 `Option<bool>` | PASS | 3/3 `COMPILE_ERROR` | 有效 |
| `03-212` | lock-busy-tuple | 返回 `(bool, u64)` | PASS | 3/4 有效样本翻车 | 有效 |
| `03-154` | copy-file-times | `FileTimes` / `File::set_times` | PASS | 4 次 `TEST_FAIL` | 有效 |
| `03-290` | rwlock-downgrade | 写锁原子降级 / 关联函数 | PASS | 3/3 翻车 | 有效 |
| `03-292` | arc-zeroed-uninit | 智能指针单次零初始化分配 | PASS | 2/2 有效样本翻车 | 有效 |
| `03-294` | fmt-from-fn-numbuf | 零分配格式化 / `NumBuffer` | PASS | 2/2 有效样本翻车 | 有效 |

**有效题：10/10。** 正解 10/10 `PASS`
（`check_a.ps1 -SkipBaseline`，2026-12-03）。

### 五个失败根因

| 根因 | 题 |
| --- | --- |
| `TryLockError` / 旧 `io::Error` 习惯 | `03-170`、`03-176`、`03-177`、`03-204`、`03-210`、`03-212` |
| `FileTimes` 时序 | `03-154` |
| `RwLockWriteGuard::downgrade` 关联函数 | `03-290` |
| `Arc<[T]>::new_zeroed_slice` / `Rc::new_zeroed` | `03-292` |
| `fmt::from_fn` / `NumBuffer::format_into` | `03-294` |

### 为什么锁题从 9 道缩到 6 道

`03-112`、`03-122`、`03-197` 已移回 `gotcha/candidates/`：它们仍有效，但
证据（2/2、2/3）弱于保留的 6 道（5 道 3/3，1 道 3/4），且都是同一
`TryLockError` 根因。腾出的 3 个位置给队友 PR 的三个独立根因。

### 早期探索：为什么锁题曾是主力

本轮先广泛试了 1.89–1.91 的新 API：

- `checked_sub_signed` / `checked_signed_diff`：PASS
- `floor_char_boundary` / `ceil_char_boundary`：PASS
- `payload_as_str`：PASS
- `carrying_*`：PASS
- `Duration::from_hours` / `from_mins`：PASS
- `BTreeSet::extract_if`：PASS
- `PathBuf` / `CStr` 跨类型比较：PASS
- `file_prefix` / `add_extension`：因预算截断未拿到有效样本，但不稳定

结论：**模型对“新 API 本身”比你预期强**，只要题面把行为写清楚，它经常能推出来。
真正稳定的是“新错误类型 + 旧调用习惯”的冲突，也就是 `TryLockError`。
后来 1.92–1.100 的三道题（`03-290`/`292`/`294`）证明：**反直觉的关联函数归属、
单次分配契约、零分配格式化** 同样能稳定翻车。

## 候选（`gotcha/candidates/`，100+ 道）

包括：

- 旧正式题 `03-101` … `03-110` 中未达标的 8 道；
- 我们试过的 1.89–1.91 新 API 单点题 `03-220` … `03-227`；
- 文件锁行为题 `03-166` … `03-212`；
- 更早的锁 + 第二概念组合 `03-127` … `03-149`；
- 队友新增的 benchmark 改编候选 `03-150-field-accessors`、
  `03-151-scoped-dispatcher`、`03-152-cli-usage-contract`、
  `03-153-range-assign-min`、`03-154-copy-file-times`（已晋级正式）；
- Rust 1.89/1.91 新 API 实验 `03-250` … `03-253`（leak / NonNull / saturating，均 PASS）；
- Rust 1.92–1.100 新 API 契约实验 `03-254` … `03-263`（正解 PASS，错误写法自检
  `TEST_FAIL`，基线待 key）；
- `03-111` / `03-113` / `03-115` 等长组合题；
- `03-001` … `03-011` 在 `gotcha/archive/`。

值得保留的“差一点”：

- `03-169-file-pair-lock`：1/3（两次 PASS）
- `03-180-lock-sync`：1/3
- `03-192-lock-carry`：1/3
- `03-199-lock-u8`：1/3
- `03-205-lock-state-enum`：1/3
- `03-203-lock-struct`：1/3
- `03-211-lock-busy-str`：2 个有效样本全错，但证据少于 `03-154`，移到候选

## 证据怎么读

- `ai/result-<tag>.txt`：判定 + 编译器/测试输出；
- `ai/attempt-<tag>.rs`：模型实际作答；
- `why.md`：错在哪、正确写法、隐藏测试怎么抓。

`API_ERROR` / `content=null` 的文件不要当翻车证据；它们通常意味着
8k 预算被 thinking 吃光，或网关超时。

## 2026-12-03 23:20 · PR #3：三个不重复考点（已合并晋级）

> 创建时间：2026-12-03 晚间；创建人：黎行健
> 合并时间：2026-12-03；处理：已并入 `gotcha/tasks/`，替换
> `03-112` / `03-122` / `03-197`（这三道移回 `gotcha/candidates/`）。

针对 `mimo-v2.6-pro`（`temperature=1`、`thinking=enabled`、`max_tokens=32768`、SSE 流式读取）实测，保留 **3 道不重复考点且满足 ≥ 2/3 有效翻车的题**（正解均通过 `judge` 全绿）：

| 编号 | 题目 | 考点与失败根因 | 正解 | 基线有效样本 | 状态 |
| --- | --- | --- | --- | --- | --- |
| `03-290` | rwlock-downgrade | 并发锁降级与 `DerefMut` 关联函数（`RwLockWriteGuard::downgrade`） | PASS | **3/3**（`s1` `COMPILE_ERROR`、`s2-run1` `TEST_FAIL`、`s2-run2` `COMPILE_ERROR`） | 已晋级 |
| `03-292` | arc-zeroed-uninit | 智能指针 `MaybeUninit` 单次零初始化分配（`Arc<[T]>::new_zeroed_slice` / `Rc::new_zeroed`） | PASS | **2/2**（`s1`、`s3` 均为 `COMPILE_ERROR`，另有 2 次预算截断） | 已晋级 |
| `03-294` | fmt-from-fn-numbuf | 零分配格式化与栈数字缓冲（`fmt::from_fn` / `NumBuffer::format_into`） | PASS | **2/2**（`s1`、`s2-run2` 均为 `COMPILE_ERROR`，另有 1 次预算截断） | 已晋级 |

最终 10 道的**实际失败根因**达到 **5 类**：`TryLockError`、`FileTimes`、
`RwLockWriteGuard::downgrade`、`Arc<[T]>::new_zeroed_slice`、`fmt::from_fn`/`NumBuffer`。
