# A 灵感池与实验队列

> 更新：2026-12-03。
> 目标不是“随便想坑”，而是从 **Rust 1.89–1.91 的版本漂移**里找模型稳定翻车的点。
> 当前正式题有效性：10/10，全部围绕 `File::try_lock*` / `TryLockError`。
> 本文件记录实验过程、失败点和候选池。

## 1. 已知稳定点

| 点 | API | 为什么稳 |
| --- | --- | --- |
| 文件锁 | `File::try_lock*` → `Result<(), TryLockError>` | 模型有 `fs2` / `io::Error` 旧习惯，直接把返回值当 `bool` 或 `io::Result` |
| 共享/排他锁 | 同上 + `lock_shared` / `unlock` | 同一类型错，换一组行为仍然翻车 |

这两点已经做成 `03-112`、`03-122`。后续新题可以复用“锁”作为保底，
但**只重复锁没有新意**，优先找新的类型/语义漂移。

## 2. 从本机 rust-src 扫出的 1.89–1.91 新 API

本机是 Rust 1.91.0，`rust-src` 里有全部 `#[stable(..., since = "...")]`。
筛选标准：

1. 截止日期（模型自报 2025-06-30）之后；
2. 有**新的返回类型、错误类型、trait impl 或 const 语义**；
3. 题面能写清楚，隐藏测试只测题面行为；
4. 不依赖平台/unsafe/外部 crate。

### 1.89（2025-08）

- `File::lock` / `lock_shared` / `try_lock` / `try_lock_shared` / `unlock`
- `TryLockError { WouldBlock, Error(io::Error) }`，含 `From<TryLockError> for io::Error`
- `PathBuf::leak` / `OsString::leak`
- `Result::flatten`
- `NonNull::from_ref` / `from_mut` / provenance 系列（偏 unsafe，不做）

### 1.90（2025-09）

- `u*::checked_sub_signed` / `saturating_sub_signed` / `wrapping_sub_signed` /
  `overflowing_sub_signed`（无符号减有符号，负数/极值很容易错）
- `CString: PartialEq<CStr>` 及反向/`Cow` 变体
- `u*::checked_signed_diff` 是 1.91，但和上面一起做很自然

### 1.91（2025-10）

- `u*::checked_signed_diff`：差值必须落在有符号范围，`MAX/0` 这种要 `None`
- `u*::carrying_add` / `borrowing_sub` / `carrying_mul` / `carrying_mul_add`
- `str::floor_char_boundary` / `ceil_char_boundary`（const）
- `Path::file_prefix`：第一个非开头点之前，和 `file_stem`（最后一个点）不同
- `PathBuf::add_extension` / `Path::with_added_extension`：追加，不是替换
- `PathBuf`/`Path` 与 `str`/`String` 的 `PartialEq`（注意是 `str`，不是 `&str`）
- `PanicHookInfo::payload_as_str`：只识别 `&str` / `String`
- `BTreeMap::extract_if` / `BTreeSet::extract_if`（range + predicate + 惰性）
- `Duration::from_hours` / `from_mins`（const，溢出 panic）
- `array::repeat`；`strict_*` 整数运算；`Ipv4Addr::from_octets` 等

## 3. 本轮 8 道实验题

已放在 `gotcha/candidates/`，正解全部通过 `judge`，等待基线采样。

| 编号 | 题目 | 灵感 | 预期翻车点 |
| --- | --- | --- | --- |
| `03-150-mixed-sub` | 无符号减有符号 + `checked_signed_diff` | 1.90/1.91 | 负数、`i64::MIN`、`u64::MAX` 差值 |
| `03-151-char-boundary` | UTF-8 边界取整 | 1.91 | const + 2/3/4 字节字符中间 |
| `03-152-path-prefix` | `file_prefix` + 追加扩展名 | 1.91 | 用 `file_stem`/`set_extension` 代替 |
| `03-153-panic-payload` | `payload_as_str` | 1.91 | 只 downcast `&str`，漏 `String`/非字符串 |
| `03-154-carrying-arith` | 进位/借位/乘法 | 1.91 | 进位语义、`carrying_mul` 高低位 |
| `03-155-duration-const` | const 小时/分钟 | 1.91 | 溢出回绕、const 调用 |
| `03-156-btree-set-range` | BTreeSet 区间惰性抽取 | 1.91 | range 边界、提前 drop |
| `03-157-path-cstr-eq` | 跨类型 `PartialEq` | 1.90/1.91 | `PartialEq<str>` 写成 `PartialEq<&str>` |

## 4. 低概率 / 先不做

- `Result::flatten`、`array::repeat`、`Duration` 正常值、`Ipv4Addr::from_octets`：
  语义太直，模型即使不知道也能从题面推出来。
- `strict_*`：用 `checked_*().unwrap()` 就能过，区分度低。
- `PathBuf::leak` / `OsString::leak`：`Box::leak` 可以替代，隐藏测试难区分。
- `NonNull` / provenance / SIMD：涉及 unsafe 或平台，不适合题面红线。
- 1.88 及以前：模型基本都会，除非有极偏的边界。

## 5. 采样方法

```powershell
cd final\rbench
$env:MIMO_MAX_TOKENS = "8192"
$env:MIMO_HTTP_TIMEOUT_SECS = "180"
$env:RBENCH_TEST_TIMEOUT_SECS = "60"
cargo run --release --bin baseline -- ..\..\gotcha\candidates\03-150-mixed-sub --runs 1 --tag b1
```

- 先每道 1 次，快速筛；
- 出现 `COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT` 的，再补 2 次；
- `API_ERROR` 是网关问题，不计入翻车；
- 2/3 达标后，移到 `gotcha/tasks/`，补 `why.md`，并更新 `STATUS.md`。

## 6. 本轮结果（持续更新）

### 新 API 单点题（多数 PASS）

| 题 | 结果 | 说明 |
| --- | --- | --- |
| 03-150-mixed-sub | PASS | 8k 首次截断，16k/32k 后正解逻辑全对 |
| 03-151-char-boundary | PASS | 模型自己写了 const 边界扫描 |
| 03-152-path-prefix | 截断 | 8k/16k 都在 thinking 耗尽，未拿到有效样本 |
| 03-153-panic-payload | PASS | 能识别 `&str` / `String` payload |
| 03-154-carrying-arith | PASS | 进位/借位/乘法全对 |
| 03-155-duration-const | PASS | const 和溢出都处理了 |
| 03-156-btree-set-range | PASS | 区间 + 惰性语义全对 |
| 03-157-path-cstr-eq | PASS | 直接用了 `PartialEq<str>` / `PartialEq<CStr>` |

结论：**“新 API”本身不足以骗到模型**。只要题面把行为写清楚，它经常能推出来。

### 锁 wrapper（真正有效）

| 题 | 结果 | 说明 |
| --- | --- | --- |
| 03-169-file-pair-lock | 1/3 | 两次 PASS，一次 `try_lock()?` |
| **03-170-lock-exclusive-bool** | **3/3 编译错** | 直接 `file.try_lock()`，把它当 `Result<bool, io::Error>` |
| **03-177-lock-truncate** | **3/3 编译错** | 编造 `std::fs::TryLockResult` |
| 03-180-lock-sync | 1/3 | 补的两次都 PASS |
| 03-192-lock-carry | 1/3 | 一次 `TryLockError::kind()`，后面 PASS |
| **03-197-lock-file-two** | **2/3 编译错** | 模型对 `TryLockError` 调 `.kind()` |
| **03-204-lock-is-busy** | **3/3 编译错** | `if file.try_lock()?` |
| **03-210-lock-busy-option** | **3/3 编译错** | `if file.try_lock()?` |
| **03-211-lock-busy-str** | **2 个有效样本全错** | 一次字符串写反，一次 `Ok(true)` |
| **03-212-lock-busy-tuple** | **3/4 有效样本翻车** | `.kind()` + 忙时返回真实长度 |
| 03-199-lock-u8 | 1/3 | `let acquired = file.try_lock()?` |
| 03-176-lock-len-exclusive | **3/3 编译错** | 同一个类型错 |

**稳定结论**：

1. 排他锁 `File::try_lock` 是这个模型最稳定的版本漂移点；
2. 让函数**直接包装 `&File`**、不打开文件时，模型最容易直接透传返回值；
3. 一旦它开始写 `OpenOptions`，反而会顺手写 `match`，通过率明显上升；
4. `TryLockError` 没有 `kind()`，模型经常把它当 `io::Error`；
5. 8k 预算下 thinking 很容易耗尽，**16k 是目前比较稳的筛选预算**，32k 只用于确认。

### 最终正式 10 道

`03-112`、`03-122`、`03-170`、`03-176`、`03-177`、`03-197`、`03-204`、
`03-210`、`03-211`、`03-212`。

全部正解 PASS，全部满足基线翻车条件。它们共享 `TryLockError` 根因，
但业务/返回形状不同；这是本轮广泛尝试后唯一稳定的方向。

## 7. 结果记录

每道题在 `ai/result-<tag>.txt` 里保留判定；`STATUS.md` 只写汇总。
成功晋级的题必须写清楚：

- 模型实际写了什么；
- 标准库 1.89–1.91 的正确签名/语义；
- 为什么隐藏测试能抓住；
- 哪些是“预算耗尽”，不能算概念错。
