# A 正解自检（快照）

> 生成时间：2026-12-02
> 本文件是阶段性快照；逐题基线与证据以 `gotcha/STATUS.md` 为准。
> 重新生成：`cd final\rbench; .\check_a.ps1 -SkipBaseline`

| Task | Solution | 基线样本 | Valid |
| --- | --- | --- | --- |
| 03-101-as-chunks | PASS | 1/1 PASS | 否 |
| 03-102-vec-extract-if | PASS | 3/3 PASS | 否 |
| 03-103-btreemap-extract-if | PASS | 1/1 PASS | 否 |
| 03-105-io-pipe | PASS | 1/1 PASS | 否 |
| 03-106-cell-array | PASS | 1/1 PASS | 否 |
| 03-107-float-next-after | PASS | 1/1 PASS | 否 |
| 03-109-hashmap-extract-if | PASS | 1/1 PASS | 否 |
| 03-110-disjoint-mut | PASS | 1/1 PASS | 否 |
| 03-112-sys-bundle | PASS | 2/2 COMPILE_ERROR | 是 |
| 03-122-lock-shared | PASS | 2/3 COMPILE_ERROR | 是 |

正解 10/10 PASS；有效题 2/10。
