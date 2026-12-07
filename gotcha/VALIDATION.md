# A 部分自检结果

生成时间：2026-12-07（`check_a.ps1 -SkipBaseline`，10/10 正解 PASS）

> 口径：`max_tokens=131072`（128k）、单请求 1200 秒（20 分钟）。
> 基线列来自各题 `ai/result-*.txt`（tag `h*` / `k*`）。
> 被本地超时误杀的运行不计入；`API_ERROR` 不计入。

| Task | Solution | Runs | Valid |
| --- | --- | --- | --- |
| 03-008-vec2-operator-matrix | PASS | C / C | 是（2/2） |
| 03-269-lock-trio | PASS | P / C / C | 是（2/3） |
| 03-279-recover-downgrade | PASS | C / C / C | 是（3/3） |
| 03-306-lock-both-shared | PASS | P / C / C | 是（2/3） |
| 03-330-downgrade-and-pipe | PASS | C / P / C | 是（2/3） |
| 03-332-downgrade-and-wake | PASS | C / C / P | 是（2/3） |
| 03-335-lock-trio-and-share-mode | PASS | C / C / C | 是（3/3） |
| 03-337-shared-cleanup-and-interval | PASS | C / P / C | 是（2/3） |
| 03-338-shared-cleanup-and-countdown | PASS | C / C / P | 是（2/3） |
| 03-346-lock-trio-and-countdown | PASS | C / C / P | 是（2/3） |

C = `COMPILE_ERROR`，P = `PASS`。  
全部 10 道正解 `PASS`，基线均满足“3 次里至少 2 次翻车”。

知识点（8 类）：`TryLockError`、RwLock 降级/中毒、运算符 trait 矩阵、
`std::io::pipe`、`std::task::Wake`、Windows `share_mode`、
`TryFrom` 校验、迭代器 trait 矩阵。

> 注：`03-336-lock-trio-and-atomic` 因题面歧义（忙时 `u64` 未定义），
> 补全后模型 3/3 PASS，已移回候选；替换为 `03-346`。
