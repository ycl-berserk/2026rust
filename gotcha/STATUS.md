# A 部分状态（2026-12-04 定稿）

> 判定规则：正解隐藏测试全绿；基线 3 次里至少 2 次
> `COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT`。
> `API_ERROR` / 预算耗尽（`finish_reason=length`、`content=null`）/ 被超时误杀
> 都不计入翻车。
>
> **概念覆盖（重要）**：最终 10 道只覆盖 **2 个失败根因**——
> `TryLockError`（8 道）与 `RwLockWriteGuard::downgrade` / `PoisonError`（2 道）。
> 2026-12-04 复测过程见 `MEASUREMENT-2026-12-04.md`。

## 正式 10 道（`gotcha/tasks/`）

| 编号 | 题目 | 考点 | 正解 | 基线证据 | 状态 |
| --- | --- | --- | --- | --- | --- |
| `03-170` | lock-exclusive-bool | `try_lock` → `Result<bool, io::Error>` | PASS | PASS / C / C | 有效（2/3） |
| `03-268` | lock-busy-len | 忙闲 + 文件长度（u64 语义写明） | PASS | C / PASS / C | 有效（2/3） |
| `03-269` | lock-trio | 排他 / 共享 / `(bool,u64)` 三函数 | PASS | C ×3 | 有效（3/3） |
| `03-275` | lock-pair-cleanup | 双文件加锁 + 失败清理 | PASS | C / C / PASS | 有效（2/3） |
| `03-279` | recover-downgrade | 中毒写锁恢复 + 原子降级 | PASS | C / C | 有效（2/2） |
| `03-301` | lock-quad | 四种返回形状 | PASS | C ×3 | 有效（3/3） |
| `03-302` | lock-all-files | 多文件加锁 + 失败全部释放 | PASS | C / C | 有效（2/2） |
| `03-304` | rwlock-poison-read | 读/写锁中毒恢复 + 降级 | PASS | C ×3 | 有效（3/3） |
| `03-305` | lock-option-pair | `Option<bool>` 排他 / 共享 | PASS | C / PASS / C | 有效（2/3） |
| `03-306` | lock-both-shared | 双文件共享锁 + 失败清理 | PASS | C ×3 | 有效（3/3） |

（C = `COMPILE_ERROR`；`03-279` / `03-302` 各有 1–2 次被超时误杀，不计入。）

**有效题：10/10。** 正解 10/10 `PASS`
（`check_a.ps1 -SkipBaseline`，2026-12-04）。

### 两个失败根因

| 根因 | 题 |
| --- | --- |
| `TryLockError`：1.89 的 `File::try_lock*` 返回 `Result<(), TryLockError>`，模型按旧习惯写 `if file.try_lock()?` / `Ok(true)` 匹配 `Result` | `03-170`、`03-268`、`03-269`、`03-275`、`03-301`、`03-302`、`03-305`、`03-306` |
| `RwLockWriteGuard::downgrade`（1.92，关联函数）+ `PoisonError` 恢复 | `03-279`、`03-304` |

### 为什么 12-04 换了题

用用户提供的 key 复测（32k）后，旧 10 道里只有 `03-170` / `03-204` 仍满足 2/3；
`03-154`、`03-176`、`03-177`、`03-210`、`03-212`、`03-290`、`03-292`、`03-294`
移回 `gotcha/candidates/`。其中：

- `03-212` 的题面没写 `u64` 语义（违反“不测题面没写的行为”），用公平版
  `03-268` 替代；
- `03-154`（`FileTimes`）、`03-292`（零初始化）、`03-294`（零分配格式化）
  在当前模型下**不再稳定翻车**（3/3 PASS 或 thinking 截断 / 网关 500）；
- 队友 PR #3 的三道题同样不再复现，保留在候选里作为历史记录。

新增的 9 道都是“多个锁函数 / 锁清理 / 中毒恢复 + 降级”这类组合，
因为单函数单点题在当前模型下通过率过高。

## 候选（`gotcha/candidates/`，120+ 道）

包括：

- 旧正式题 `03-101` … `03-110` 中未达标的 8 道；
- 12-04 移出的旧正式题 `03-154/176/177/204/210/212/290/292/294`；
- 锁 + 第二概念组合 `03-127` … `03-149`；
- 队友 benchmark 改编 `03-150` … `03-153`；
- 1.89–1.100 新 API 实验 `03-250` … `03-266`（多数 PASS 或截断）；
- 1.92–1.100 契约实验 `03-254` … `03-289`
  （地址语义、分配复用、零初始化、零分配格式化、FileTimes 组合等）。
- `03-001` … `03-011` 在 `gotcha/archive/`。

值得保留的“差一点”：

- `03-278-lock-and-times`、`03-283-format-both`：题面和测试都成立，
  但网关返回 HTTP 500，尚未拿到有效样本；
- `03-281-zeroed-both`、`03-287-times-and-locks`、`03-288-zeroed-and-locks-simple`：
  模型一次通过，说明这些知识点在当前模型下已不构成障碍。

## 证据怎么读

- `ai/result-<tag>.txt`：判定 + 编译器/测试输出；
- `ai/attempt-<tag>.rs`：模型实际作答；
- `why.md`：错在哪、正确写法、隐藏测试怎么抓。

`API_ERROR` / `content=null` 的文件不要当翻车证据；它们通常意味着
thinking 预算被吃光、网关超时或被本地超时误杀。
