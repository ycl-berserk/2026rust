# A 部分交接说明

> 更新：2026-12-04（定稿）。
> 先看 `gotcha/STATUS.md`（逐题证据）、`gotcha/MEASUREMENT-2026-12-04.md`
> （复测过程）和 `gotcha/IDEAS.md`（灵感池/实验记录）。

## 一句话状态

- **正式 10 道题全部有效**：正解 10/10 `PASS`，基线全部满足“3 次里至少 2 次翻车”。
- 但只覆盖 **2 个失败根因**：8 道 `File::try_lock*` / `TryLockError`
  （多函数 / 锁清理组合），2 道 `RwLockWriteGuard::downgrade` + `PoisonError`。
- 2026-12-04 用用户提供的 key 复测后发现模型明显变强：
  `FileTimes`、零初始化分配、零分配格式化、地址语义、分配复用等方向
  要么 3/3 PASS，要么 thinking 截断 / 网关 500，无法稳定翻车。
- 工具链为 **1.100.1**；候选池 120+ 道。

## 正式 10 道（`gotcha/tasks/`）

| 编号 | 题目 | 考点 | 基线证据 |
| --- | --- | --- | --- |
| `03-170` | lock-exclusive-bool | `try_lock` → `Result<bool, io::Error>` | PASS / C / C |
| `03-268` | lock-busy-len | 忙闲 + 文件长度（u64 语义写明） | C / PASS / C |
| `03-269` | lock-trio | 排他 / 共享 / `(bool,u64)` | C ×3 |
| `03-275` | lock-pair-cleanup | 双文件加锁 + 失败清理 | C / C / PASS |
| `03-279` | recover-downgrade | 中毒写锁恢复 + 原子降级 | C / C |
| `03-301` | lock-quad | 四种返回形状 | C ×3 |
| `03-302` | lock-all-files | 多文件加锁 + 失败全部释放 | C / C |
| `03-304` | rwlock-poison-read | 读/写锁中毒恢复 + 降级 | C ×3 |
| `03-305` | lock-option-pair | `Option<bool>` 排他 / 共享 | C / PASS / C |
| `03-306` | lock-both-shared | 双文件共享锁 + 失败清理 | C ×3 |

C = `COMPILE_ERROR`。

两个根因：

```text
1. File::try_lock* 返回 Result<(), TryLockError>
   模型写 if file.try_lock()? / 用 Ok(true)|Ok(false) 匹配 Result

2. RwLockWriteGuard::downgrade(guard) 是关联函数（1.92）
   模型写 guard.downgrade()；同时还要处理 PoisonError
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
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-301-lock-quad `
    ..\..\gotcha\tasks\03-301-lock-quad\src\lib.rs
```

### 基线

```powershell
$env:MIMO_API_KEY  = "..."      # 只放环境变量，不要提交
$env:MIMO_BASE_URL = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1"
$env:MIMO_MAX_TOKENS = "16384"  # 可选；默认不传，使用模型/网关上限
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-301-lock-quad --runs 1 --tag b1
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
