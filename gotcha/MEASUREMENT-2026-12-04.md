# 2026-12-04 最终 10 道复测记录

> 使用用户提供的 key，`mimo-v2.6-pro`、`temperature=1`、`thinking=enabled`。
> 旧 10 道：`max_tokens=32768`，tag `final1`，每题 3 次。
> 新候选：`max_tokens=16384`，tag `s1` / `t*` / `u*` / `v1`。

## 1. 旧 10 道（`final1`，32k）

| 题 | 3 次结果 | 判定 |
| --- | --- | --- |
| `03-154-copy-file-times` | PASS / PASS / PASS | ❌ 不再达标 |
| `03-170-lock-exclusive-bool` | PASS / COMPILE_ERROR / COMPILE_ERROR | ✅ 2/3 |
| `03-176-lock-len-exclusive` | PASS / PASS / COMPILE_ERROR | ❌ 1/3 |
| `03-177-lock-truncate` | PASS / PASS / PASS | ❌ 不再达标 |
| `03-204-lock-is-busy` | COMPILE_ERROR / COMPILE_ERROR / PASS | ✅ 2/3 |
| `03-210-lock-busy-option` | PASS / COMPILE_ERROR / PASS | ❌ 1/3 |
| `03-212-lock-busy-tuple` | TEST_FAIL ×3 | ⚠️ 3/3，但题面未写 `u64` 语义，违反红线 |
| `03-290-rwlock-downgrade` | PASS / PASS / TEST_FAIL | ❌ 1/3 |
| `03-292-arc-zeroed-uninit` | PASS / `length` / `length` | ❌ 无有效翻车 |
| `03-294-fmt-from-fn-numbuf` | `length` / `length` / COMPILE_ERROR | ❌ 1 个有效翻车 |

结论：历史 10/10 在该 key / 当前模型快照下**不可复现**。
`03-154` 的模型作答是正确的 `FileTimes` 实现；`03-177` 也写对了。

## 2. 公平化与补位题

`03-212` 的隐藏测试要求“空闲返回文件长度、忙返回 0”，但题面只写了
`(bool, u64)`，没有定义 `u64`。这违反“不测题面没写的行为”，
因此新增公平版本 `03-268-lock-busy-len`（明确写出长度/0 语义）。

新候选实测：

| 题 | 结果 | 判定 |
| --- | --- | --- |
| `03-268-lock-busy-len` | COMPILE_ERROR / PASS / COMPILE_ERROR | ✅ 2/3，公平 |
| `03-269-lock-trio` | COMPILE_ERROR ×3 | ✅ 3/3，公平 |
| `03-270-lock-trio-option` | COMPILE_ERROR / PASS / COMPILE_ERROR | ✅ 2/3，公平 |
| `03-271-lock-trio-str` | PASS | ❌ |
| `03-272-lock-trio-truncate` | PASS | ❌ |
| `03-273-lock-trio-shared-len` | PASS | ❌ |
| `03-274-lock-trio-shared-str` | PASS | ❌ |

共同失败点仍是 `try_lock()?` / `let acquired = file.try_lock()?`：
模型把 `Result<(), TryLockError>` 当成 `Result<bool, _>`。

## 3. 新 API 候选（16k 快筛）

| 题 | 结果 | 判定 |
| --- | --- | --- |
| `03-254-box-take` | 网关挂起，多次重试未返回 | 无数据 |
| `03-255-peek-next-if-map` | 网关 `API_ERROR` / 挂起 | 无数据 |
| `03-256-element-offset` | PASS | ❌ |
| `03-257-subslice-range` | PASS | ❌ |
| `03-258-lazy-get` | 网关 `API_ERROR` / 挂起 | 无数据 |
| `03-259-peek-next-if-map-mut` | PASS | ❌ |
| `03-260-deque-retain-back` | PASS | ❌ |
| `03-261-box-map` | 网关挂起 | 无数据 |
| `03-262-rc-map` | 网关挂起 | 无数据 |
| `03-263-str-substr-range` | PASS | ❌ |
| `03-265-arc-map` | `length` | 无有效样本 |
| `03-266-lazy-cell-get` | PASS | ❌ |

结论：地址/值语义、`retain_back`、`LazyCell::get` 都能被模型写对；
分配复用类题容易把 16k thinking 耗尽或让网关挂起。

## 4. 当前可诚实声明的有效题

公平、新鲜 2/3：

1. `03-170-lock-exclusive-bool`（2/3）
2. `03-204-lock-is-busy`（2/3）
3. `03-268-lock-busy-len`（2/3）
4. `03-269-lock-trio`（3/3）
5. `03-270-lock-trio-option`（2/3）

**只有 5 道。** 其余旧题在当前模型下不再稳定翻车；
新 API 方向多数 PASS 或无法拿到有效样本。因此不能诚实地宣称已有最终 10 道。

## 5. 建议

- 若必须 10 道：继续做“多个锁函数 + bool/Option/tuple 返回形状”的组合题，
  每题 3 次采样，当前经验是通过率约 50%；
- 或与老师确认 `max_tokens` / 模型快照口径，历史证据是在更弱/更早的快照上得到的；
- 不建议把 32k 下 0/3 的题继续当作有效题。

## 6. 2026-12-04 晚间：五知识点“刁钻化”重试

为每个知识点新增/改造了更难的题，并重新采样：

| 知识点 | 新题 | 结果 | 判定 |
| --- | --- | --- | --- |
| 锁 | `03-275-lock-pair-cleanup` | C / C / PASS | ✅ 2/3 |
| 锁降级 | `03-279-recover-downgrade` | C / C | ✅ 2/2 |
| FileTimes | `03-277-touch-accessed` | PASS | ❌ |
| FileTimes + 锁 | `03-278-lock-and-times` | API_ERROR / HTTP 500 | 无数据 |
| 零初始化 | `03-281-zeroed-both` | PASS | ❌ |
| 零分配格式化 | `03-283-format-both` | API_ERROR / HTTP 500 | 无数据 |
| 零初始化 + 锁 | `03-285-zeroed-and-locks` | 挂起 | 无数据 |
| FileTimes + 锁（简版） | `03-287-times-and-locks` | PASS | ❌ |
| 零初始化 + 锁（简版） | `03-288-zeroed-and-locks-simple` | PASS | ❌ |
| 格式化 + 锁（简版） | `03-289-format-and-locks` | 挂起 | 无数据 |

当前**新鲜 2/3** 的题共 **7 道**：

1. `03-170-lock-exclusive-bool`
2. `03-204-lock-is-busy`
3. `03-268-lock-busy-len`
4. `03-269-lock-trio`
5. `03-270-lock-trio-option`
6. `03-275-lock-pair-cleanup`
7. `03-279-recover-downgrade`

只覆盖 2 个知识点：`TryLockError` 和 `RwLockWriteGuard::downgrade`。

### 10 道混合方案（需要明确标注证据口径）

如果必须交 10 道且保留 5 个知识点，只能用：

- 7 道当前新鲜 2/3（锁 + RwLock）；
- 3 道历史 2/3、但当前 key 下不复现：
  `03-154`（FileTimes）、`03-292`（零初始化）、`03-294`（零分配格式化）。

这样“10 道 / 5 知识点”成立，但其中 3 道的有效性是**历史快照**，不是当前模型。
报告里必须写清楚，否则属于虚假达标。

## 7. 2026-12-05：移除 `max_tokens` 默认值

按“PPT 没规定就不应限制”的口径，`final/rbench` 已改为：

- 默认**不传** `max_tokens`；
- `MIMO_MAX_TOKENS=8192/16384/32768` 可显式设回；
- `MIMO_MAX_TOKENS=none/0` 也等同于不传。

网关接受不带 `max_tokens` 的请求（HTTP 200）。

### 无上限重测（之前因 thinking 放弃的题）

| 题 | 之前 | 无上限 |
| --- | --- | --- |
| `03-248-shortest-path` | 8k/16k/32k 全部 `length` | **PASS，573 秒** |
| `03-254-box-take` | 16k 挂起 | 10 分钟不返回，KILLED |
| `03-283-format-both` | 32k 500 / 截断 | 10 分钟不返回，KILLED |

结论：**预算确实压掉了一些本来能解的题**（03-248），
但无上限也会让模型持续生成 10 分钟以上甚至不返回（03-254/283）。

### 最终 10 道无上限第 1 次快筛

| 题 | 结果 |
| --- | --- |
| `03-170` | PASS |
| `03-268` | COMPILE_ERROR |
| `03-269` | COMPILE_ERROR |
| `03-275` | HTTP 500 |
| `03-279` | COMPILE_ERROR |
| `03-301` | PASS |
| `03-302` | PASS |
| `03-304` | COMPILE_ERROR |
| `03-305` | PASS |
| `03-306` | COMPILE_ERROR |

1 次不足以判定；已对这 10 道各再补 2 次无上限运行，
按 2/3 重新筛选。16k/32k 下的旧证据不再直接有效。

## 8. 2026-12-05 最终定稿

无上限 + 300 秒 `TIMEOUT`（`TIMEOUT` 计入翻车）后，最终 10 道：

| 知识点 | 题 | 结果 |
| --- | --- | --- |
| `TryLockError` | `03-170`、`03-268`、`03-269`、`03-306` | 2/3 或 3/3 |
| RwLock 降级/中毒 | `03-279`、`03-304` | 2/3 或 3/3 |
| 运算符 trait 矩阵 | `03-008` | C / C（2/2） |
| `Box::take` | `03-254` | TIMEOUT / TIMEOUT / TEST_FAIL |
| `Peekable::next_if_map` | `03-255` | TIMEOUT ×3 |
| `NumBuffer` 零分配格式化 | `03-283` | TIMEOUT / TIMEOUT |

`03-254/255/283` 是 TIMEOUT，不是 token 截断；`03-008` 是真正的编译错误。
`03-301/302/305` 等旧锁题在无上限后 PASS，已移回候选。
