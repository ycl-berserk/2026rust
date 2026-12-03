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
| `03-220-mixed-sub` | 无符号减有符号 + `checked_signed_diff` | 1.90/1.91 | 负数、`i64::MIN`、`u64::MAX` 差值 |
| `03-221-char-boundary` | UTF-8 边界取整 | 1.91 | const + 2/3/4 字节字符中间 |
| `03-222-path-prefix` | `file_prefix` + 追加扩展名 | 1.91 | 用 `file_stem`/`set_extension` 代替 |
| `03-223-panic-payload` | `payload_as_str` | 1.91 | 只 downcast `&str`，漏 `String`/非字符串 |
| `03-224-carrying-arith` | 进位/借位/乘法 | 1.91 | 进位语义、`carrying_mul` 高低位 |
| `03-225-duration-const` | const 小时/分钟 | 1.91 | 溢出回绕、const 调用 |
| `03-226-btree-set-range` | BTreeSet 区间惰性抽取 | 1.91 | range 边界、提前 drop |
| `03-227-path-cstr-eq` | 跨类型 `PartialEq` | 1.90/1.91 | `PartialEq<str>` 写成 `PartialEq<&str>` |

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
cargo run --release --bin baseline -- ..\..\gotcha\candidates\03-220-mixed-sub --runs 1 --tag b1
```

- 先每道 1 次，快速筛；
- 出现 `COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT` 的，再补 2 次；
- `API_ERROR` 是网关问题，不计入翻车；
- 2/3 达标后，移到 `gotcha/tasks/`，补 `why.md`，并更新 `STATUS.md`。

## 6. 本轮结果（持续更新）

### 新 API 单点题（多数 PASS）

| 题 | 结果 | 说明 |
| --- | --- | --- |
| 03-220-mixed-sub | PASS | 8k 首次截断，16k/32k 后正解逻辑全对 |
| 03-221-char-boundary | PASS | 模型自己写了 const 边界扫描 |
| 03-222-path-prefix | 截断 | 8k/16k 都在 thinking 耗尽，未拿到有效样本 |
| 03-223-panic-payload | PASS | 能识别 `&str` / `String` payload |
| 03-224-carrying-arith | PASS | 进位/借位/乘法全对 |
| 03-225-duration-const | PASS | const 和溢出都处理了 |
| 03-226-btree-set-range | PASS | 区间 + 惰性语义全对 |
| 03-227-path-cstr-eq | PASS | 直接用了 `PartialEq<str>` / `PartialEq<CStr>` |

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

### 最终正式 10 道（2026-12-03 定稿）

`03-170`、`03-176`、`03-177`、`03-204`、`03-210`、`03-212`、
`03-154`、`03-290`、`03-292`、`03-294`。

全部正解 PASS，全部满足基线翻车条件，覆盖 5 个独立根因：
`TryLockError`（6 道）、`FileTimes`、`RwLockWriteGuard::downgrade`、
`Arc/Rc::new_zeroed*`、`fmt::from_fn` / `NumBuffer`。
`03-112` / `03-122` / `03-197` 证据较弱，已移回候选。

## 7. 结果记录

每道题在 `ai/result-<tag>.txt` 里保留判定；`STATUS.md` 只写汇总。
成功晋级的题必须写清楚：

- 模型实际写了什么；
- 标准库 1.89–1.91 的正确签名/语义；
- 为什么隐藏测试能抓住；
- 哪些是“预算耗尽”，不能算概念错。

## 8. Rust 1.92–1.100 新 API（2026-12-03）

工具链已从 1.91.0 升级到 **1.100.1**（`rustup update stable`；官方源卡住时用
`RUSTUP_DIST_SERVER=https://rsproxy.cn`）。模型自报截止 2025-06-30，
因此 1.92–1.100 全是盲区。

这一轮不再赌“单点新 API”，而是找**自然写法会错**的契约：
返回形状、地址/值语义、是否触发副作用、失败时是否保留状态。

新增候选（正解全部 `PASS`；典型错误写法全部被隐藏测试抓成 `TEST_FAIL`；
基线待 `MIMO_API_KEY`）：

| 编号 | 考点 | 为什么可能翻车 |
| --- | --- | --- |
| `03-254-box-take` | `Box::take`（1.100） | 返回 `(T, Box<MaybeUninit<T>>)` 且必须复用同一分配；`*boxed` + 重新分配会挂在地址检查 |
| `03-255-peek-next-if-map` | `Peekable::next_if_map`（1.94） | 闭包是 `FnOnce(Item) -> Result<R, Item>`；`Err` 必须把元素放回，旧思路会丢元素 |
| `03-256-element-offset` | `[T]::element_offset`（1.94） | 按地址而不是按值；等值独立对象必须返回 `None` |
| `03-257-subslice-range` | `[T]::subslice_range`（1.98） | 同样按地址；等值但不同分配必须返回 `None` |
| `03-258-lazy-get` | `LazyLock::get` / `force_mut`（1.94） | `get` 不能触发初始化；用 `Deref` 会触发 |
| `03-259-peek-next-if-map-mut` | `Peekable::next_if_map_mut`（1.94） | 返回 `None` 时元素要放回，并保留闭包对元素的修改 |
| `03-260-deque-retain-back` | `VecDeque::retain_back`（1.99） | 语义是“保留末尾 `len` 个”，不是 `truncate` 保留前缀 |
| `03-261-box-map` | `Box::map`（1.100） | 同布局时必须复用原分配；`Box::new(f(*b))` 地址会变 |
| `03-262-rc-map` | `Rc::map`（1.100） | 唯一引用且同布局时复用分配；共享时必须保持原值 |
| `03-263-str-substr-range` | `str::substr_range`（1.98） | 按地址取子切片范围；`find` 对等值字面量会误报 |

自检用的错误写法：

- 254：`let value = *boxed; (value, Box::new(MaybeUninit::uninit()))`
- 255 / 259：取出元素后 `Err` / `None` 直接丢弃，不放回
- 256 / 257：`iter().position(|x| x == element)` 或 `windows` 按值比较
- 258：`peek` 用 `&*cell` 触发初始化
- 260：用 `VecDeque::truncate(len)`（保留前 `len` 个）
- 261 / 262：`Box::new(f(*b))` / `Rc::new(f(&*rc))`，丢失分配复用
- 263：用 `str::find` 做按值查找

被否掉的方向：

- `core::mem::conjure_zst`：`unsafe fn`，不适合“禁止 unsafe”的红线；
- `Vec::from_fn`、`Option::map_or_default`、`bool::toggle`、`PathBuf::into_string`：
  行为太直，模型即使不知道也能用旧 API 写对；
- `String::from_utf8_lossy_owned`：有效 UTF-8 情况下
  `String::from_utf8(v)` 本来就复用分配，难以区分。

### 基线阻塞（本会话）

本会话环境没有 `MIMO_API_KEY`（进程 / 用户 / 机器级都为空）；
用 `DEEPSEEK_API_KEY` 打同一个网关返回 `HTTP 401 Invalid token`。
因此 254–260 目前只有正解与错误写法自检，**没有基线样本**。
拿到 key 后建议：

```powershell
$env:MIMO_API_KEY = "..."
$env:MIMO_MAX_TOKENS = "16384"
$env:MIMO_HTTP_TIMEOUT_SECS = "180"
cd final\rbench
cargo run --release --bin baseline -- ..\..\gotcha\candidates\03-254-box-take --runs 1 --tag z1
```

先每题 1 次；出现 `COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT` 的再补到 3 次。
`API_ERROR` / `finish_reason=length` / `content=null` 不计入翻车。
