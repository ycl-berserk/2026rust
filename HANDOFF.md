# A 部分交接说明

> 更新：2026-12-07（定稿）。
> 先看 `gotcha/STATUS.md`（逐题证据）、`gotcha/MEASUREMENT-2026-12-07.md`
> （128k 复测过程）和 `gotcha/IDEAS.md`（灵感池/实验记录）。

## 一句话状态

- **正式 10 道题全部有效**：正解 10/10 `PASS`，基线全部满足“3 次里至少 2 次翻车”。
- 覆盖 **9 类知识点**（见下表）。
- `rbench` 默认 `max_tokens=131072`（128k）、单请求 1200 秒（20 分钟）。
- 网关在 **851 秒**返回 HTTP 500，所以最终 10 道**全部是真实编译/测试失败**，
  不依赖 TIMEOUT。
- 工具链 **1.100.1**；候选池 140+ 道。

## 正式 10 道（`gotcha/tasks/`）

| 编号 | 题目 | 考点 | 基线证据 |
| --- | --- | --- | --- |
| `03-008` | vec2-operator-matrix | 运算符 trait 矩阵 | C / C |
| `03-269` | lock-trio | `TryLockError` 三函数 | P / C / C |
| `03-279` | recover-downgrade | 中毒恢复 + 原子降级 | C / C / C |
| `03-306` | lock-both-shared | 共享锁 + 清理 | P / C / C |
| `03-330` | downgrade-and-pipe | 降级 + `std::io::pipe` | C / P / C |
| `03-332` | downgrade-and-wake | 降级 + `std::task::Wake` | C / C / P |
| `03-335` | lock-trio-and-share-mode | 锁 trio + `share_mode(0)` | C / C / C |
| `03-336` | lock-trio-and-atomic | 锁 trio + `try_update` | C / TEST_FAIL / C |
| `03-337` | shared-cleanup-and-interval | 共享锁清理 + `TryFrom` | C / P / C |
| `03-338` | shared-cleanup-and-countdown | 共享锁清理 + 迭代器 trait | C / C / P |

C = `COMPILE_ERROR`，P = `PASS`。

失败方式：

```text
1. TryLockError：模型写 if file.try_lock()? / 用 Ok(true) 匹配 Result
2. RwLockWriteGuard::downgrade(guard) 是关联函数；模型写 guard.downgrade()
3. PoisonError：中毒锁必须 into_inner()
4. Sum 在 std::iter，不在 std::ops
5. Wake::wake_by_ref 签名必须是 self: &Arc<Self>
6. std::io::pipe / share_mode(0) / AtomicUsize::try_update / TryFrom 校验
7. 迭代器 trait 矩阵：Iterator + DoubleEnded + ExactSize + Fused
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
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-008-vec2-operator-matrix `
    ..\..\gotcha\tasks\03-008-vec2-operator-matrix\src\lib.rs
```

### 基线

```powershell
$env:MIMO_API_KEY  = "..."      # 只放环境变量，不要提交
$env:MIMO_BASE_URL = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1"
$env:MIMO_MAX_TOKENS = "131072"  # 128k；助教新口径
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-008-vec2-operator-matrix --runs 1 --tag b1
```

并行时给不同 `--tag`，每个进程写自己的 `ai/result-<tag>.txt`。
**注意**：网关对长思考题会挂住或返回 500，建议用
`Start-Process` + `WaitForExit(300000)` 之类的方式加超时。

### 10 题自检

```powershell
cd final\rbench
powershell -ExecutionPolicy Bypass -File .\check_a.ps1 -SkipBaseline
```

会重新判 10 道正解，结果写 `gotcha/VALIDATION.md`。

## 候选与旧题

- `gotcha/candidates/`（120+ 道）：12-04 移出的旧正式题
  `03-154/176/177/204/210/212/290/292/294`、1.89–1.100 新 API 实验
  `03-250` … `03-289`（地址语义、分配复用、零初始化、零分配格式化、
  FileTimes 组合）、锁 + 第二概念组合等。
- `gotcha/archive/`（11 道）：更早的候选。

## 已知问题 / 后续

1. **只有 2 个根因**：若老师要求 5 类概念，需要再找 3 个当前模型仍会翻车的点；
   目前最可靠的是“多函数 + 锁清理 / 中毒恢复”组合。
2. **网关不稳**：并发 > 2 容易 `API_ERROR`；复杂题会挂住或 500，
   需要外部超时兜底。
3. **8k/16k/32k**：长题会 `finish_reason=length`、`content=null`；
   16k 是当前比较稳的筛选预算，32k 只用于确认。
4. **模型知识截止**：自报 2025-06-30，但 12-04 的实测表明它对
   1.92–1.100 的新 API 已经相当熟，不能再当作盲区。

## B / C

- B：只读 `gotcha/tasks/` 这 10 道，入口见 `harness/README.md`。
- C：独立 workspace，要求见 `project/README.md`。
- 目录归属、分支、冲突点见 `COLLAB.md`。
