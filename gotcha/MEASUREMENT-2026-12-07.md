# 2026-12-07 128k / 20min 复测

> 助教新口径：reasoning/output 预算可从 16k 开到 128k；
> baseline 单次执行上限 20 分钟。
> `rbench` 已改为默认 `max_tokens=131072`、`MIMO_HTTP_TIMEOUT_SECS=1200`。

## 1. 网关硬超时

对之前的长思考题（`03-254`、`03-255`、`03-283`）：

- 128k / 20min：**851 秒**后返回 `HTTP 500 Internal Server Error`；
- 64k / 20min：同样 **851 秒** 500。

说明不是 `max_tokens` 太大，也不是我们本地 20 分钟超时，
而是网关/上游在约 14 分 11 秒有一条硬超时。
**“20 分钟 baseline”在当前网关下无法实现。**

## 2. 6 道锁/RwLock 的 128k 复核

| 题 | 3 次 | 判定 |
| --- | --- | --- |
| `03-269-lock-trio` | PASS / COMPILE_ERROR / COMPILE_ERROR | ✅ 2/3 |
| `03-279-recover-downgrade` | COMPILE_ERROR ×3 | ✅ 3/3 |
| `03-306-lock-both-shared` | PASS / COMPILE_ERROR / COMPILE_ERROR | ✅ 2/3 |
| `03-170-lock-exclusive-bool` | COMPILE_ERROR / PASS / PASS | ❌ 1/3 |
| `03-268-lock-busy-len` | PASS / PASS / COMPILE_ERROR | ❌ 1/3 |
| `03-304-rwlock-poison-read` | PASS / COMPILE_ERROR / 500 | ❌ 1/2 |

## 3. 非锁题

| 题 | 结果 | 判定 |
| --- | --- | --- |
| `03-008-vec2-operator-matrix` | COMPILE_ERROR / COMPILE_ERROR | ✅ 2/2 |
| `03-318/319/322`（TryFrom） | 补 derive 要求后 0/3、0/3、1/3 | ❌ |
| `03-323/325/326/327` | 多数 PASS | ❌ |

## 4. 当前结论

128k 口径下，现有题目只剩 **4 道**满足 2/3：

1. `03-269-lock-trio`
2. `03-279-recover-downgrade`
3. `03-306-lock-both-shared`
4. `03-008-vec2-operator-matrix`

`03-170`、`03-268`、`03-304` 在 128k 下失效；
`03-254/255/283` 因网关 500 无法作为 `TIMEOUT` 证据。

## 5. 需要确认

1. 128k 是**必须用满**，还是“上限可以到 128k、仍可用 16k/32k”？
   如果是后者，之前的 16k/32k 证据是否仍有效？
2. 网关在 851 秒返回 500，是否有办法把上游超时调到 20 分钟？
   否则 20 分钟 baseline 无法执行。
3. 如果 128k 必须用满且网关不修，需要重新设计更难的题目；
   当前 A 的题目池在该口径下只剩 4 道。

## 6. 复合题与最终 10 道（12-07）

针对 128k 下模型更强的问题，改做**复合题**：每道含一个强触发点
（`downgrade` 关联函数 / `TryLockError` / `Sum` 路径 / 锁清理），
再叠加一个不同知识点。

| 题 | 复合内容 | 3 次 | 判定 |
| --- | --- | --- | --- |
| `03-330` | 降级 + `std::io::pipe` | C / P / C | ✅ 2/3 |
| `03-332` | 降级 + `std::task::Wake` | C / C / P | ✅ 2/3 |
| `03-335` | 锁 trio + `share_mode(0)` | C / C / C | ✅ 3/3 |
| `03-346` | 锁 trio + 迭代器 trait 矩阵 | C / C / P | ✅ 2/3 |
| `03-337` | 共享锁清理 + `TryFrom` 校验 | C / P / C | ✅ 2/3 |
| `03-338` | 共享锁清理 + 迭代器 trait 矩阵 | C / C / P | ✅ 2/3 |

加上原有的 `03-269`（2/3）、`03-279`（3/3）、`03-306`（2/3）、
`03-008`（2/2），最终 10 道全部达标，覆盖 8 类知识点，
且全部是真实编译错误 / 测试失败，不依赖 TIMEOUT。

## 7. 修过的公平性问题

- `03-318/319/322` 的隐藏测试用了 `assert_eq!`，需要 `Debug + PartialEq`，
  但题面没要求 derive —— 补进题面后模型基本都 PASS，已移出正式题。
- `03-336` 的题面只写“被挡住返回忙”，没规定忙时 `u64` 是 `0` 还是长度，
  而隐藏测试要求 `(true, 0)`（同学反馈）—— 补全题面后模型 3/3 PASS，
  已移出正式题，用 `03-346`（锁 trio + 迭代器 trait）替换。
- `03-327` 的隐藏测试漏了 `use std::ops::RangeBounds`，参考实现都编译错 —— 已修。
- `03-212` 的 `u64` 语义题面没写 —— 用公平版替换。
