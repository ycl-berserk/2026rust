# A 部分状态（2026-12-03 里程碑）

> 判定规则：正解隐藏测试全绿；基线 3 次里至少 2 次
> `COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT`。
> `API_ERROR` / 预算耗尽（`finish_reason=length`、`content=null`）不计入翻车。
>
> **概念覆盖**：按“任务内容”可论证 5 类；按“实际失败根因”目前只有
> 2 类（`TryLockError`、`FileTimes`）。详见 `CONCEPT_COVERAGE.md`。

## 正式 10 道（`gotcha/tasks/`）

| 编号 | 题目 | 考点 | 正解 | 基线证据 | 状态 |
| --- | --- | --- | --- | --- | --- |
| `03-112` | sys-bundle | 文件锁 + pipe + Cell | PASS | 2/2 `COMPILE_ERROR` | 有效 |
| `03-122` | lock-shared | 共享锁 / 排他锁 | PASS | 前 3 次 2 次 `COMPILE_ERROR` | 有效 |
| `03-170` | lock-exclusive-bool | `try_lock` → `Result<bool, io::Error>` | PASS | 3/3 `COMPILE_ERROR` | 有效 |
| `03-176` | lock-len-exclusive | 排他锁 + 读取长度 | PASS | 3/3 `COMPILE_ERROR` | 有效 |
| `03-177` | lock-truncate | 排他锁 + 清空文件 | PASS | 3/3 `COMPILE_ERROR` | 有效 |
| `03-197` | lock-file-two | 同时锁两个文件 | PASS | b1/b3 错，b5 PASS | 有效（2/3） |
| `03-204` | lock-is-busy | 忙闲判断 | PASS | 3/3 `COMPILE_ERROR` | 有效 |
| `03-210` | lock-busy-option | 返回 `Option<bool>` | PASS | 3/3 `COMPILE_ERROR` | 有效 |
| `03-212` | lock-busy-tuple | 返回 `(bool, u64)` | PASS | 3/4 有效样本翻车 | 有效 |
| `03-154` | copy-file-times | `FileTimes` / `File::set_times` | PASS | 4 次 `TEST_FAIL` | 有效 |

**有效题：10/10。** 正解 10/10 `PASS`。

### 共同翻车点

9 道围绕 **Rust 1.89 的 `File::try_lock*` / `TryLockError`**，
另有 1 道是队友贡献的 `FileTimes` / `File::set_times`（`03-154`）。
锁题里模型反复出现四类错误：

1. 把 `try_lock()` 直接当 `Result<bool, io::Error>` 或 `bool` 返回；
2. 写 `if !file.try_lock()?` / `let acquired = file.try_lock()?`；
3. 对 `TryLockError` 调用 `.kind()`，把它当 `io::Error`；
4. 编造 `std::fs::TryLockResult`，或在忙/闲语义上写反。

### 为什么 9 道围绕文件锁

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
因此 9 道锁题采用同一根因、不同返回形状/业务规则的变体；
`03-154` 则来自队友的 benchmark 改编，覆盖 `FileTimes`，增加概念多样性。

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

## 2026-12-03 23:20 · 新增不重复考点候选题（待队长审查后替换）

> 创建时间：2026-12-03 晚间；创建人：黎行健
> 说明：以下题目目前**暂存为 `gotcha/candidates/` 下的候选题**，未改动原有 `gotcha/tasks/` 与仓库配置，待队长审查后再决定是否替换进正式 10 题。

针对 `mimo-v2.6-pro`（`temperature=1`、`thinking=enabled`、`max_tokens=32768`、SSE 流式读取）实测，保留 **3 道不重复考点且满足 ≥ 2/3 有效翻车的候选题**（正解均通过 `judge` 全绿；其余未达标或 32k 截断的实验草稿已清理）：

| 编号 | 题目 | 考点与失败根因 | 正解 | 基线有效样本 | 状态 |
| --- | --- | --- | --- | --- | --- |
| `03-290` | rwlock-downgrade | 并发锁降级与 `DerefMut` 关联函数（`RwLockWriteGuard::downgrade`） | PASS | **3/3**（`s1` `COMPILE_ERROR`、`s2-run1` `TEST_FAIL`、`s2-run2` `COMPILE_ERROR`） | 候选（待审查） |
| `03-292` | arc-zeroed-uninit | 智能指针 `MaybeUninit` 单次零初始化分配（`Arc<[T]>::new_zeroed_slice` / `Rc::new_zeroed`） | PASS | **2/2**（`s1`、`s3` 均为 `COMPILE_ERROR`，另有 2 次预算截断） | 候选（待审查） |
| `03-294` | fmt-from-fn-numbuf | 零分配格式化与栈数字缓冲（`fmt::from_fn` / `NumBuffer::format_into`） | PASS | **2/2**（`s1`、`s2-run2` 均为 `COMPILE_ERROR`，另有 1 次预算截断） | 候选（待审查） |

> 替换建议（供队长参考）：若审查通过，可用这 3 道替换 `gotcha/tasks/` 中任意 3 道重复的 `File::try_lock*` 变体（例如 `03-170`、`03-176`、`03-177`），即可使 10 道正式题的**实际失败根因**达到 **5 类**（`TryLockError`、`FileTimes`、`RwLockWriteGuard::downgrade`、`Arc<[T]>::new_zeroed_slice`、`fmt::from_fn`/`NumBuffer`）。
