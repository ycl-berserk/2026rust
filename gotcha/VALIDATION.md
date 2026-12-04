# A 部分自检结果

生成时间：2026-12-04（`check_a.ps1 -SkipBaseline`，10/10 正解 PASS）

> 基线列来自各题 `ai/result-*.txt`（2026-12-04 用用户 key 实测，`max_tokens=16384`，
> 另有 2 道在 32768 下复核）。被 4–5 分钟超时误杀的运行不计入。

| Task | Solution | Runs | Valid |
| --- | --- | --- | --- |
| 03-170-lock-exclusive-bool | PASS | PASS / COMPILE_ERROR / COMPILE_ERROR | 是（2/3） |
| 03-268-lock-busy-len | PASS | COMPILE_ERROR / PASS / COMPILE_ERROR | 是（2/3） |
| 03-269-lock-trio | PASS | COMPILE_ERROR ×3 | 是（3/3） |
| 03-275-lock-pair-cleanup | PASS | COMPILE_ERROR / COMPILE_ERROR / PASS | 是（2/3） |
| 03-279-recover-downgrade | PASS | COMPILE_ERROR / COMPILE_ERROR | 是（2/2，2 次被超时误杀） |
| 03-301-lock-quad | PASS | COMPILE_ERROR ×3 | 是（3/3） |
| 03-302-lock-all-files | PASS | COMPILE_ERROR / COMPILE_ERROR | 是（2/2，1 次被超时误杀） |
| 03-304-rwlock-poison-read | PASS | COMPILE_ERROR ×3 | 是（3/3） |
| 03-305-lock-option-pair | PASS | COMPILE_ERROR / PASS / COMPILE_ERROR | 是（2/3） |
| 03-306-lock-both-shared | PASS | COMPILE_ERROR ×3 | 是（3/3） |

全部 10 道正解 `PASS`，基线均满足“3 次里至少 2 次翻车”。

失败根因只有 2 类：`TryLockError`（8 道）与
`RwLockWriteGuard::downgrade` / `PoisonError`（2 道）。
详见 `MEASUREMENT-2026-12-04.md`。
