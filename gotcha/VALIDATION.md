# A 部分自检结果

生成时间：2026-12-17（`check_a.ps1 -SkipBaseline`，10/10 正解 PASS）

> 口径：`max_tokens=131072`（128k）、单请求 1200 秒（20 分钟）。
> 被本地超时误杀或网关 `API_ERROR` 的运行不计入。

| Task | Solution | Runs | Valid |
| --- | --- | --- | --- |
| 03-269-lock-trio | PASS | C / P / C | 是（2/3） |
| 03-279-recover-downgrade | PASS | C / C / P | 是（2/3） |
| 03-330-downgrade-and-pipe | PASS | P / C / C | 是（2/3） |
| 03-332-downgrade-and-wake | PASS | C / 500 / 500；补跑 C / C | 是（3/3 有效） |
| 03-338-shared-cleanup-and-countdown | PASS | T / C / C | 是（3/3） |
| 03-346-lock-trio-and-countdown | PASS | C / C / C | 是（3/3） |
| 03-352-lock-trio-and-wake | PASS | P / C / C | 是（2/3） |
| 03-354-shared-cleanup-and-pipe | PASS | C / 500 / C | 是（2/2 有效） |
| 03-357-downgrade-and-lock-trio | PASS | C / 500 / 500；补跑 P / C | 是（2/3 有效） |
| 03-359-shared-cleanup-and-lock-trio | PASS | C / C / P | 是（2/3） |

C = `COMPILE_ERROR`，P = `PASS`，T = `TEST_FAIL`。  
全部 10 道正解 `PASS`，基线均满足“3 次里至少 2 次翻车”。

知识点（5 类）：`TryLockError`、RwLock 降级/中毒、`std::io::pipe`、
`std::task::Wake`、迭代器 trait 矩阵。
