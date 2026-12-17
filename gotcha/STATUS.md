# A 部分状态（2026-12-17 定稿）

> 判定规则：正解隐藏测试全绿；基线 3 次里至少 2 次
> `COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT`。`API_ERROR` 与被本地超时误杀不计入。
>
> **口径**：`max_tokens=131072`（128k）、单请求 20 分钟（1200 秒）。
>
> **知识点覆盖**：最终 10 道覆盖 **5 类**知识点。

## 正式 10 道（`gotcha/tasks/`）

| 编号 | 题目 | 知识点 | 正解 | 基线证据（128k） |
| --- | --- | --- | --- | --- |
| `03-269` | lock-trio | `TryLockError` 三函数 | PASS | C / P / C（2/3） |
| `03-279` | recover-downgrade | 中毒恢复 + 原子降级 | PASS | C / C / P（2/3） |
| `03-330` | downgrade-and-pipe | 降级 + `std::io::pipe` | PASS | P / C / C（2/3） |
| `03-332` | downgrade-and-wake | 降级 + `std::task::Wake` | PASS | C / 500 / 500；补跑 C / C（3/3） |
| `03-338` | shared-cleanup-and-countdown | 共享锁清理 + 迭代器 trait 矩阵 | PASS | T / C / C（3/3） |
| `03-346` | lock-trio-and-countdown | 锁 trio + 迭代器 trait 矩阵 | PASS | C / C / C（3/3） |
| `03-352` | lock-trio-and-wake | 锁 trio + `std::task::Wake` | PASS | P / C / C（2/3） |
| `03-354` | shared-cleanup-and-pipe | 共享锁清理 + `std::io::pipe` | PASS | C / 500 / C（2/2 有效） |
| `03-357` | downgrade-and-lock-trio | 降级 + 锁 trio | PASS | C / 500 / 500；补跑 P / C（2/3） |
| `03-359` | shared-cleanup-and-lock-trio | 共享锁清理 + 锁 trio | PASS | C / C / P（2/3） |

C = `COMPILE_ERROR`，P = `PASS`，T = `TEST_FAIL`。  
**有效题：10/10**，正解 10/10 `PASS`（`check_a.ps1 -SkipBaseline`，2026-12-17）。

### 5 类知识点

| 知识点 | 题 |
| --- | --- |
| `TryLockError` / `File::try_lock*` | `03-269`、`03-338`、`03-346`、`03-352`、`03-354`、`03-359` |
| `RwLockWriteGuard::downgrade` + `PoisonError` | `03-279`、`03-330`、`03-332`、`03-357` |
| `std::io::pipe` 匿名管道 | `03-330`、`03-354` |
| `std::task::Wake` / `Waker` | `03-332`、`03-352` |
| 迭代器 trait 矩阵（`DoubleEnded`/`ExactSize`/`Fused`） | `03-338`、`03-346` |

## 12-17 的取舍

- 12-16 复跑后 `03-008`（0/3）、`03-306`（1/3）、`03-335`（1/3）、`03-337`（1/3）
  失效，移回候选。
- 补位尝试中只有 4 道达标：`03-352`、`03-354`、`03-357`、`03-359`；
  其余 `03-342`、`03-347`–`03-356`、`03-358` 均 PASS 或不到 2/3，留在候选。
- 新增题统一使用“强触发点 + 一个已验证组件”的组合：
  `lock trio` + `wake`、`shared cleanup` + `pipe`、`downgrade` + `lock trio`、
  `shared cleanup` + `lock trio`。

详见 `MEASUREMENT-2026-12-17.md`。

## 候选（`gotcha/candidates/`，170+ 道）

- 12-16/17 移出的正式题：`03-008`、`03-306`、`03-335`、`03-337`；
- 更早移出的 `03-154/170/176/177/204/210/212/268/275/290/292/294/301/302/304/305/318/319/322/336`；
- 复合题草稿 `03-331` … `03-359` 中未晋级的部分。

## 证据怎么读

- `ai/result-<tag>.txt`：判定 + 编译器/测试输出；
- `ai/attempt-<tag>.rs`：模型实际作答；
- `why.md`：错在哪、正确写法、隐藏测试怎么抓。

`API_ERROR` 不要当翻车证据；`TIMEOUT` 只有在模型真的超过 20 分钟才计入，
而当前网关在 851 秒左右就 500，所以长思考题目前无法作为 `TIMEOUT` 证据。
