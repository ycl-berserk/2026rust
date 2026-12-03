# A 部分交接说明

> 更新：2026-12-03。
> 先看 `gotcha/STATUS.md`（逐题证据）和 `gotcha/IDEAS.md`（灵感池/实验记录）。

## 一句话状态

- **正式 10 道题全部有效**：正解 10/10 `PASS`，基线全部满足“3 次里至少 2 次翻车”。
- 覆盖 **5 个独立失败根因**：6 道 `File::try_lock*` / `TryLockError`、
  1 道 `03-154-copy-file-times`（`FileTimes`），以及队友 PR 的
  `03-290`（`RwLockWriteGuard::downgrade`）、`03-292`（`Arc/Rc::new_zeroed*`）、
  `03-294`（`fmt::from_fn` / `NumBuffer`）。
- 广泛试过 1.89–1.100 的其他新 API（`checked_sub_signed`、`floor_char_boundary`、
  `payload_as_str`、`carrying_*`、`Duration::from_hours`、`BTreeSet::extract_if`、
  `PathBuf`/`CStr` 比较、分配/地址语义等），模型大多能自己推出来，不能稳定翻车。
- 工具、候选池（100+ 道）、旧题（11 道）、实验记录都已整理；工具链为 **1.100.1**。

## 正式 10 道（`gotcha/tasks/`）

| 编号 | 题目 | 考点 | 基线证据 |
| --- | --- | --- | --- |
| `03-170` | lock-exclusive-bool | `try_lock` → `Result<bool, io::Error>` | 3/3 `COMPILE_ERROR` |
| `03-176` | lock-len-exclusive | 排他锁 + 读取长度 | 3/3 `COMPILE_ERROR` |
| `03-177` | lock-truncate | 排他锁 + 清空文件 | 3/3 `COMPILE_ERROR` |
| `03-204` | lock-is-busy | 忙闲判断 | 3/3 `COMPILE_ERROR` |
| `03-210` | lock-busy-option | 返回 `Option<bool>` | 3/3 `COMPILE_ERROR` |
| `03-212` | lock-busy-tuple | 返回 `(bool, u64)` | 3/4 有效样本翻车 |
| `03-154` | copy-file-times | `FileTimes` / `File::set_times` | 4 次 `TEST_FAIL` |
| `03-290` | rwlock-downgrade | 写锁原子降级 / 关联函数 | 3/3 翻车 |
| `03-292` | arc-zeroed-uninit | 智能指针单次零初始化分配 | 2/2 有效样本翻车 |
| `03-294` | fmt-from-fn-numbuf | 零分配格式化 / `NumBuffer` | 2/2 有效样本翻车 |

`03-112` / `03-122` / `03-197` 仍在 `gotcha/candidates/`，证据有效但弱于保留的 6 道锁题。

共同根因（5 类）：

```text
1. File::try_lock* 返回 Result<(), TryLockError>
   模型把它当 bool / io::Result<bool> / io::Error

2. FileTimes / File::set_times 的字段与时序

3. RwLockWriteGuard::downgrade 是关联函数
   模型写成 guard.downgrade() 或误判 std 不支持

4. Arc<[T]>::new_zeroed_slice / Rc::new_zeroed
   模型把切片 DST 关联函数写到 Arc<u64> 上

5. fmt::from_fn / NumBuffer::format_into
   模型编造 FromFn::new / NumBuffer::as_str 等方法
```

## 题目目录格式

```text
gotcha/tasks/03-xxx/
  prompt.md        # 题面：签名 + 行为 + 约束
  Cargo.toml       # 包名固定 task；rust-version 按题目（1.91/1.92/1.98/1.100）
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

- `gotcha/candidates/`（100+ 道）：1.89–1.100 单点新 API、锁 + 第二概念、
  长代码组合、锁返回形状、分配/地址语义，以及队友新增的 benchmark 改编候选；
  多数 PASS 或预算截断，适合替换/消融。
- `gotcha/archive/`（11 道）：JSON 解析器、零分配排序、grapheme、
  线程安全注册表、Formatter 等，正解和反向验证通过，但基线大多 3/3 PASS。

## 已知问题 / 后续

1. **概念覆盖已解决**：最终 10 道覆盖 5 个独立失败根因；
   新的实验方向（`03-254` … `03-263`）还没有基线，见 `gotcha/IDEAS.md`。
2. **网关不稳**：并发 > 2 容易 `API_ERROR`；单请求 1–4 分钟，
   32k 长请求可能 20 分钟不返回。
3. **8k 预算不够**：长题会 `finish_reason=length`、`content=null`；
   16k 是当前比较稳的筛选预算，32k 只用于确认。
4. **模型知识截止**：自报 2025-06-30；1.89–1.100 的新 API 是主要盲区。
5. **本会话没有 `MIMO_API_KEY`**：无法复跑最终 10 道基线；
   已有证据来自各题 `ai/result-*.txt`（队友 3 道）和历史样本。

## B / C

- B：只读 `gotcha/tasks/` 这 10 道，入口见 `harness/README.md`。
- C：独立 workspace，要求见 `project/README.md`。
- 目录归属、分支、冲突点见 `COLLAB.md`。
