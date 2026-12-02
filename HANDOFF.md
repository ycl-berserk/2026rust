# A 部分交接说明

> 更新：2026-12-03。
> 先看 `gotcha/STATUS.md`（逐题证据）和 `gotcha/IDEAS.md`（灵感池/实验记录）。

## 一句话状态

- **正式 10 道题全部有效**：正解 10/10 `PASS`，基线全部满足“3 次里至少 2 次翻车”。
- 9 道围绕 **Rust 1.89 的 `File::try_lock*` / `TryLockError`**，
  不是同一道题改名，而是不同返回形状/业务规则的独立变体；
  另 1 道是队友贡献的 `03-154-copy-file-times`（`FileTimes`）。
- 广泛试过 1.89–1.91 的其他新 API（`checked_sub_signed`、`floor_char_boundary`、
  `payload_as_str`、`carrying_*`、`Duration::from_hours`、`BTreeSet::extract_if`、
  `PathBuf`/`CStr` 比较），模型大多能自己推出来，不能稳定翻车。
- 工具、候选池（97 道）、旧题（11 道）、实验记录都已整理。

## 正式 10 道（`gotcha/tasks/`）

| 编号 | 题目 | 考点 | 基线证据 |
| --- | --- | --- | --- |
| `03-112` | sys-bundle | 文件锁 + pipe + Cell | 2/2 `COMPILE_ERROR` |
| `03-122` | lock-shared | 共享锁 / 排他锁 | 2/3 `COMPILE_ERROR` |
| `03-170` | lock-exclusive-bool | `try_lock` → `Result<bool, io::Error>` | 3/3 `COMPILE_ERROR` |
| `03-176` | lock-len-exclusive | 排他锁 + 读取长度 | 3/3 `COMPILE_ERROR` |
| `03-177` | lock-truncate | 排他锁 + 清空文件 | 3/3 `COMPILE_ERROR` |
| `03-197` | lock-file-two | 同时锁两个文件 | 2/3 `COMPILE_ERROR` |
| `03-204` | lock-is-busy | 忙闲判断 | 3/3 `COMPILE_ERROR` |
| `03-210` | lock-busy-option | 返回 `Option<bool>` | 3/3 `COMPILE_ERROR` |
| `03-154` | copy-file-times | `FileTimes` / `File::set_times` | 4 次 `TEST_FAIL` |
| `03-212` | lock-busy-tuple | 返回 `(bool, u64)` | 3/4 有效样本翻车 |

共同根因：

```text
File::try_lock* 返回 Result<(), std::fs::TryLockError>
模型把它当 bool / io::Result<bool> / io::Error
```

典型错法：

```rust
pub fn try_lock_exclusive(file: &File) -> io::Result<bool> {
    file.try_lock()          // Result<(), TryLockError>，类型不匹配
}

if !file.try_lock()? { ... } // () 不是 bool

Err(e) if e.kind() == WouldBlock // TryLockError 没有 kind()
```

## 题目目录格式

```text
gotcha/tasks/03-xxx/
  prompt.md        # 题面：签名 + 行为 + 约束
  Cargo.toml       # 包名固定 task；rust-version = "1.91"
  src/lib.rs       # 正解
  tests/hidden.rs  # 隐藏测试（use task::...）
  why.md           # AI 错在哪、正确写法、隐藏测试怎么抓
  ai/              # 基线作答与判定（result-<tag>.txt / attempt-<tag>.rs）
```

## 怎么跑

### 判正解

```powershell
cd final\rbench
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-170-lock-exclusive-bool `
    ..\..\gotcha\tasks\03-170-lock-exclusive-bool\src\lib.rs
```

### 基线

```powershell
$env:MIMO_API_KEY  = "..."      # 只放环境变量，不要提交
$env:MIMO_BASE_URL = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1"
$env:MIMO_PROXY    = "http://127.0.0.1:7897"   # 直连超时再加
$env:MIMO_MAX_TOKENS = "16384"  # 8k 很快，但长题 thinking 容易耗尽

cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-170-lock-exclusive-bool --runs 1 --tag b1
```

并行时给不同 `--tag`，每个进程写自己的 `ai/result-<tag>.txt`。

### 10 题自检

```powershell
cd final\rbench
powershell -ExecutionPolicy Bypass -File .\check_a.ps1 -SkipBaseline
```

会重新判 10 道正解，结果写 `gotcha/VALIDATION.md`。

## 候选与旧题

- `gotcha/candidates/`（97 道）：1.89–1.91 单点新 API、锁 + 第二概念、
  长代码组合、锁返回形状，以及队友新增的 5 道 benchmark 改编候选；
  多数 PASS 或预算截断，适合替换/消融。
- `gotcha/archive/`（11 道）：JSON 解析器、零分配排序、grapheme、
  线程安全注册表、Formatter 等，正解和反向验证通过，但基线大多 3/3 PASS。

## 已知问题 / 后续

1. **10 道同根因**：如果老师要求“概念多样”，需要另找至少一个新的稳定翻车点；
   目前只确认 `TryLockError`。
2. **网关不稳**：并发 > 2 容易 `API_ERROR`；单请求 1–4 分钟，
   32k 长请求可能 20 分钟不返回。
3. **8k 预算不够**：长题会 `finish_reason=length`、`content=null`；
   16k 是当前比较稳的筛选预算，32k 只用于确认。
4. **模型知识截止**：自报 2025-06-30；1.88 及以前 API 基本都会。

## B / C

- B：只读 `gotcha/tasks/` 这 10 道，入口见 `harness/README.md`。
- C：独立 workspace，要求见 `project/README.md`。
- 目录归属、分支、冲突点见 `COLLAB.md`。
