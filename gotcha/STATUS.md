# A 部分状态（2026-12-05 定稿）

> 判定规则：正解隐藏测试全绿；基线 3 次里至少 2 次
> `COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT`。
> 2026-12-05 起 `rbench` **默认不传 `max_tokens`**；单请求超过 300 秒记为
> `TIMEOUT`（规则允许，计入翻车）。`API_ERROR` 不计入。
>
> **知识点覆盖**：最终 10 道覆盖 **6 类**：
> `TryLockError`（4）、`RwLockWriteGuard::downgrade` / `PoisonError`（2）、
> 运算符 trait 矩阵（1）、`Box::take` 分配复用（1）、
> `Peekable::next_if_map`（1）、`NumBuffer` 零分配格式化（1）。

## 正式 10 道（`gotcha/tasks/`）

| 编号 | 题目 | 知识点 | 正解 | 基线证据（无 max_tokens） |
| --- | --- | --- | --- | --- |
| `03-170` | lock-exclusive-bool | `TryLockError` | PASS | P / C / C（2/3） |
| `03-268` | lock-busy-len | `TryLockError` + 长度 | PASS | C / C / C（3/3） |
| `03-269` | lock-trio | `TryLockError` 三函数 | PASS | C / P / C（2/3） |
| `03-279` | recover-downgrade | 中毒恢复 + 原子降级 | PASS | C / P / C（2/3） |
| `03-304` | rwlock-poison-read | 读/写锁中毒 + 降级 | PASS | C / C / C（3/3） |
| `03-306` | lock-both-shared | 共享锁 + 清理 | PASS | C / C / P（2/3） |
| `03-008` | vec2-operator-matrix | 运算符 trait 矩阵 | PASS | C / C（2/2） |
| `03-254` | box-take | `Box::take` 分配复用 | PASS | TIMEOUT / TIMEOUT / TEST_FAIL（3/3） |
| `03-255` | peek-next-if-map | `Peekable::next_if_map` | PASS | TIMEOUT ×3（3/3） |
| `03-283` | format-both | `NumBuffer` 零分配格式化 | PASS | TIMEOUT / TIMEOUT（2/2；第 3 次 API_ERROR） |

C = `COMPILE_ERROR`。

**有效题：10/10。** 正解 10/10 `PASS`（`check_a.ps1 -SkipBaseline`，2026-12-05）。

### 六类知识点

| 知识点 | 题 | 翻车方式 |
| --- | --- | --- |
| `TryLockError` | `03-170`、`03-268`、`03-269`、`03-306` | 写 `if file.try_lock()?` / `Ok(true)` 匹配 `Result` |
| `RwLockWriteGuard::downgrade` + `PoisonError` | `03-279`、`03-304` | 写 `guard.downgrade()` / 中毒锁 `unwrap()` |
| 运算符 trait 矩阵 | `03-008` | `Sum` 从 `std::ops` 导入（应为 `std::iter`），或漏 impl |
| `Box::take` / 分配复用 | `03-254` | 持续 thinking；一次直接 panic |
| `Peekable::next_if_map` | `03-255` | 持续 thinking，无法安全放回元素 |
| `NumBuffer` 零分配格式化 | `03-283` | 持续 thinking，猜不存在的方法 |

`03-254`/`255`/`283` 的失败是 **TIMEOUT**（300 秒不返回），不是 token 截断；
这是当前模型对不熟悉 API 的真实行为。

## 12-05 的取舍

- `max_tokens` 默认移除：PPT 没规定，之前 16k/32k 的“翻车”有相当一部分是预算造成的。
- 无上限后 `03-301/302/305` 等锁题变成 PASS，已移回候选；
  `03-150/232/006` 等非锁题要么 PASS，要么 15 分钟不返回。
- 最终保留 6 道锁/RwLock + 4 道非锁（运算符、分配、迭代、格式化），
  覆盖 6 类知识点。

## 候选（`gotcha/candidates/`，120+ 道）

- 12-05 移出的正式题：`03-275`、`03-301`、`03-302`、`03-305`；
- 更早移出的 `03-154/176/177/204/210/212/290/292/294`；
- 1.89–1.100 新 API 实验 `03-250` … `03-289`；
- 锁 + 第二概念组合、benchmark 改编、地址/分配语义等。

## 证据怎么读

- `ai/result-<tag>.txt`：判定 + 编译器/测试输出；
- `ai/attempt-<tag>.rs`：模型实际作答；
- `why.md`：错在哪、正确写法、隐藏测试怎么抓。

`API_ERROR` 不要当翻车证据；`TIMEOUT` 是 300 秒内模型没有返回，
按规则计入翻车，但报告里要注明是“时间失败”而不是“概念错误”。
