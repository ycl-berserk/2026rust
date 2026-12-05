# A 部分自检结果

生成时间：2026-12-05（`check_a.ps1 -SkipBaseline`，10/10 正解 PASS）

> 2026-12-05 起默认不传 `max_tokens`；单请求超过 300 秒记为 `TIMEOUT`。
> 基线列来自各题 `ai/result-*.txt`（无 token 上限）。

| Task | Solution | Runs | Valid |
| --- | --- | --- | --- |
| 03-008-vec2-operator-matrix | PASS | C / C | 是（2/2） |
| 03-170-lock-exclusive-bool | PASS | P / C / C | 是（2/3） |
| 03-254-box-take | PASS | TIMEOUT / TIMEOUT / TEST_FAIL | 是（3/3） |
| 03-255-peek-next-if-map | PASS | TIMEOUT ×3 | 是（3/3） |
| 03-268-lock-busy-len | PASS | C / C / C | 是（3/3） |
| 03-269-lock-trio | PASS | C / P / C | 是（2/3） |
| 03-279-recover-downgrade | PASS | C / P / C | 是（2/3） |
| 03-283-format-both | PASS | TIMEOUT / TIMEOUT | 是（2/2） |
| 03-304-rwlock-poison-read | PASS | C / C / C | 是（3/3） |
| 03-306-lock-both-shared | PASS | C / C / P | 是（2/3） |

C = `COMPILE_ERROR`，P = `PASS`。  
全部 10 道正解 `PASS`，基线均满足“3 次里至少 2 次翻车”。

知识点：`TryLockError`（4）、RwLock 降级/中毒（2）、运算符 trait 矩阵、
`Box::take`、`Peekable::next_if_map`、`NumBuffer` 零分配格式化。
