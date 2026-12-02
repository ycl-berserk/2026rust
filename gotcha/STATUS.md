# A 部分状态（2026-12-03 里程碑）

> 判定规则：正解隐藏测试全绿；基线 3 次里至少 2 次
> `COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT`。
> `API_ERROR` / 预算耗尽（`finish_reason=length`、`content=null`）不计入翻车。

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
| `03-211` | lock-busy-str | 返回 `"free"` / `"busy"` | PASS | b1 `TEST_FAIL`、b2 `COMPILE_ERROR` | 有效（2 个有效样本全错） |
| `03-212` | lock-busy-tuple | 返回 `(bool, u64)` | PASS | 3/4 有效样本翻车 | 有效 |

**有效题：10/10。** 正解 10/10 `PASS`。

### 共同翻车点

10 道都围绕 **Rust 1.89 的 `File::try_lock*` / `TryLockError`**。
模型反复出现四类错误：

1. 把 `try_lock()` 直接当 `Result<bool, io::Error>` 或 `bool` 返回；
2. 写 `if !file.try_lock()?` / `let acquired = file.try_lock()?`；
3. 对 `TryLockError` 调用 `.kind()`，把它当 `io::Error`；
4. 编造 `std::fs::TryLockResult`，或在忙/闲语义上写反。

### 为什么 10 道都围绕文件锁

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
因此正式 10 道采用同一根因、不同返回形状/业务规则的变体，保证每道都能独立判定。

## 候选（`gotcha/candidates/`，92 道）

包括：

- 旧正式题 `03-101` … `03-110` 中未达标的 8 道；
- 1.89–1.91 新 API 单点题 `03-150` … `03-157`；
- 文件锁行为题 `03-166` … `03-212`；
- 更早的锁 + 第二概念组合 `03-127` … `03-149`；
- `03-111` / `03-113` / `03-115` 等长组合题；
- `03-001` … `03-011` 在 `gotcha/archive/`。

值得保留的“差一点”：

- `03-169-file-pair-lock`：1/3（两次 PASS）
- `03-180-lock-sync`：1/3
- `03-192-lock-carry`：1/3
- `03-199-lock-u8`：1/3
- `03-205-lock-state-enum`：1/3
- `03-203-lock-struct`：1/3

## 证据怎么读

- `ai/result-<tag>.txt`：判定 + 编译器/测试输出；
- `ai/attempt-<tag>.rs`：模型实际作答；
- `why.md`：错在哪、正确写法、隐藏测试怎么抓。

`API_ERROR` / `content=null` 的文件不要当翻车证据；它们通常意味着
8k 预算被 thinking 吃光，或网关超时。
