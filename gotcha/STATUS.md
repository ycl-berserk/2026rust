# A 部分状态（2026-12-16 复跑中）

> 判定规则：正解隐藏测试全绿；基线 3 次里至少 2 次
> `COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT`。`API_ERROR` 与被本地超时误杀不计入。
>
> **2026-12-16 复跑结果**：10 道只剩 **6 道有效**——
> `03-269`、`03-279`、`03-330`、`03-332`、`03-338`、`03-346`。
> `03-008`（0/3）、`03-306`、`03-335`、`03-337`（均 1/3）已失效。
> 详见 `MEASUREMENT-2026-12-16.md`。下面的 12-07 表格是旧记录。
>
> **口径**：助教要求 `max_tokens=131072`（128k）、单请求 20 分钟（1200 秒）。

## 正式 10 道（`gotcha/tasks/`）

| 编号 | 题目 | 知识点 | 正解 | 基线证据（128k） |
| --- | --- | --- | --- | --- |
| `03-008` | vec2-operator-matrix | 运算符 trait 矩阵（`Sum` 在 `std::iter`） | PASS | C / C（2/2） |
| `03-269` | lock-trio | `TryLockError` 三函数 | PASS | P / C / C（2/3） |
| `03-279` | recover-downgrade | 中毒恢复 + 原子降级 | PASS | C / C / C（3/3） |
| `03-306` | lock-both-shared | 共享锁 + 失败清理 | PASS | P / C / C（2/3） |
| `03-330` | downgrade-and-pipe | 降级 + `std::io::pipe` | PASS | C / P / C（2/3） |
| `03-332` | downgrade-and-wake | 降级 + `std::task::Wake` | PASS | C / C / P（2/3） |
| `03-335` | lock-trio-and-share-mode | 锁 trio + Windows `share_mode(0)` | PASS | C / C / C（3/3） |
| `03-337` | shared-cleanup-and-interval | 共享锁清理 + `TryFrom` 校验 | PASS | C / P / C（2/3） |
| `03-338` | shared-cleanup-and-countdown | 共享锁清理 + 迭代器 trait 矩阵 | PASS | C / C / P（2/3） |
| `03-346` | lock-trio-and-countdown | 锁 trio + 迭代器 trait 矩阵 | PASS | C / C / P（2/3） |

C = `COMPILE_ERROR`，P = `PASS`。  
**有效题：10/10**，正解 10/10 `PASS`（`check_a.ps1 -SkipBaseline`，2026-12-07）。

### 8 类知识点

| 知识点 | 题 |
| --- | --- |
| `TryLockError` / `File::try_lock*` | `03-269`、`03-306`、`03-335`、`03-337`、`03-338`、`03-346` |
| `RwLockWriteGuard::downgrade` + `PoisonError` | `03-279`、`03-330`、`03-332` |
| 运算符 trait 矩阵（`Sum`/`Product`/所有权组合） | `03-008` |
| `std::io::pipe` 匿名管道 | `03-330` |
| `std::task::Wake` / `Waker` | `03-332` |
| Windows `OpenOptionsExt::share_mode` | `03-335` |
| `TryFrom` 校验 + derive 契约 | `03-337` |
| 迭代器 trait 矩阵（`DoubleEnded`/`ExactSize`/`Fused`） | `03-338`、`03-346` |

## 12-07 的取舍与公平性修正

- 旧 10 道在 128k 下只剩 `03-269`、`03-279`、`03-306`、`03-008`；
  `03-170`、`03-268`、`03-304` 掉到 1/3，已移回候选。
- `03-254/255/283` 在 128k/64k 下都在 **851 秒**返回 HTTP 500，
  记 `API_ERROR`，不能再当 `TIMEOUT`；网关约 14 分钟硬超时。
- **`03-336` 被同学指出题面歧义**：`busy_len` 只写“被挡住返回忙”，
  没规定忙时 `u64` 是 `0` 还是长度，而隐藏测试要求 `(true, 0)`。
  补全题面后模型 3/3 PASS，说明原来的“翻车”有相当部分来自歧义，
  已移回候选。
- 新增 6 道复合题（`03-330/332/335/337/338/346`），
  每道含一个强触发点 + 一个不同知识点，全部 2/3 或 3/3。

详见 `MEASUREMENT-2026-12-07.md`。

## 候选（`gotcha/candidates/`，150+ 道）

- 12-07 移出的正式题：`03-336`（题面歧义，修正后 3/3 PASS）、
  `03-170`、`03-268`、`03-304`、`03-318`、`03-319`、`03-322`；
- 更早移出的 `03-154/176/177/204/210/212/290/292/294/275/301/302/305`；
- 新 API 实验、复合题草稿（`03-331/333/334/339/340/341/342/343/344/345`）等。

## 证据怎么读

- `ai/result-<tag>.txt`：判定 + 编译器/测试输出；
- `ai/attempt-<tag>.rs`：模型实际作答；
- `why.md`：错在哪、正确写法、隐藏测试怎么抓。

`API_ERROR` 不要当翻车证据；`TIMEOUT` 只有在模型真的超过 20 分钟才计入，
而当前网关在 14 分钟左右就 500，所以长思考题目前无法作为 `TIMEOUT` 证据。
