# A 部分自检结果

生成时间：2026-12-03 23:55:22（`check_a.ps1 -SkipBaseline`）

> 正解列由本次 `judge` 重跑；基线列来自各题 `ai/result-*.txt`
> 的历史样本（本会话没有 `MIMO_API_KEY`，未重跑基线）。

| Task | Solution | Runs3 | Valid |
| --- | --- | --- | --- |
| 03-154-copy-file-times | PASS | 4 次 `TEST_FAIL` | 是 |
| 03-170-lock-exclusive-bool | PASS | 3/3 `COMPILE_ERROR` | 是 |
| 03-176-lock-len-exclusive | PASS | 3/3 `COMPILE_ERROR` | 是 |
| 03-177-lock-truncate | PASS | 3/3 `COMPILE_ERROR` | 是 |
| 03-204-lock-is-busy | PASS | 3/3 `COMPILE_ERROR` | 是 |
| 03-210-lock-busy-option | PASS | 3/3 `COMPILE_ERROR` | 是 |
| 03-212-lock-busy-tuple | PASS | 3/4 有效样本翻车 | 是 |
| 03-290-rwlock-downgrade | PASS | 3/3 翻车 | 是 |
| 03-292-arc-zeroed-uninit | PASS | 2/2 有效样本翻车 | 是 |
| 03-294-fmt-from-fn-numbuf | PASS | 2/2 有效样本翻车 | 是 |

全部 10 道正解 `PASS`，基线均满足“3 次里至少 2 次翻车”。
