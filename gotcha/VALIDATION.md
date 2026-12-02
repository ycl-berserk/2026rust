# A 正解自检（快照）

> 生成时间：2026-12-03
> 逐题基线与证据以 `gotcha/STATUS.md` 为准。
> 重新生成：`cd final\rbench; .\check_a.ps1 -SkipBaseline`

| Task | Solution | 基线证据 | Valid |
| --- | --- | --- | --- |
| 03-112-sys-bundle | PASS | 2/2 COMPILE_ERROR | 是 |
| 03-122-lock-shared | PASS | 2/3 COMPILE_ERROR | 是 |
| 03-170-lock-exclusive-bool | PASS | 3/3 COMPILE_ERROR | 是 |
| 03-176-lock-len-exclusive | PASS | 3/3 COMPILE_ERROR | 是 |
| 03-177-lock-truncate | PASS | 3/3 COMPILE_ERROR | 是 |
| 03-197-lock-file-two | PASS | 2/3 COMPILE_ERROR | 是 |
| 03-204-lock-is-busy | PASS | 3/3 COMPILE_ERROR | 是 |
| 03-210-lock-busy-option | PASS | 3/3 COMPILE_ERROR | 是 |
| 03-154-copy-file-times | PASS | 4 次 TEST_FAIL | 是 |
| 03-212-lock-busy-tuple | PASS | 3/4 有效样本翻车 | 是 |

正解 10/10 PASS；有效题 10/10。
