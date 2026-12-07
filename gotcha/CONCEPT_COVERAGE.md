# 概念覆盖对照

> 2026-12-07 定稿：128k / 20min 口径，10 道覆盖 **9 类知识点**。
> 复测过程见 `MEASUREMENT-2026-12-07.md`。

## 最终 10 道的 9 类知识点

| 知识点 | 题 | 翻车方式 |
| --- | --- | --- |
| `TryLockError` / `File::try_lock*` | `03-269`、`03-306`、`03-335`、`03-336`、`03-337`、`03-338` | `if file.try_lock()?` / `Ok(true)` 匹配 `Result` |
| `RwLockWriteGuard::downgrade` + `PoisonError` | `03-279`、`03-330`、`03-332` | `guard.downgrade()` / 中毒锁 `unwrap()` |
| 运算符 trait 矩阵 | `03-008` | `Sum` 从 `std::ops` 导入（应为 `std::iter`） |
| `std::io::pipe` 匿名管道 | `03-330` | `PipeReader` / `PipeWriter` 类型契约 |
| `std::task::Wake` / `Waker` | `03-332` | `wake_by_ref` 必须是 `self: &Arc<Self>` |
| Windows `OpenOptionsExt::share_mode` | `03-335` | `share_mode(0)` 独占共享模式 |
| `AtomicUsize::try_update` | `03-336` | `Ok(旧值)` / `Err(当前值)` 语义 |
| `TryFrom` 校验 + derive 契约 | `03-337` | `start > end` 必须 `Err`；需要 `Debug + PartialEq + Eq` |
| 迭代器 trait 矩阵 | `03-338` | `Iterator` + `DoubleEnded` + `ExactSize` + `Fused` |

按“任务内容”和“实际翻车点”两种口径都是 **9 类**，满足“至少 5 类”。

**全部 10 道都是真实的编译错误或测试失败**，不依赖 `TIMEOUT`。

## 128k 口径下的历史变化

| 时间 | 口径 | 有效题 |
| --- | --- | --- |
| 12-03 | 16k/32k | 10 道（锁 + FileTimes + 队友 3 道） |
| 12-04 | 32k 复测 | 只剩 2 道 |
| 12-05 | 无 `max_tokens` | 7 道（6 锁/RwLock + 运算符矩阵） |
| 12-07 | **128k / 20min** | **10 道（6 复合 + 4 原有）** |

## 已尝试但当前模型不再翻车

| 方向 | 题 | 结果 |
| --- | --- | --- |
| `FileTimes` / `File::set_times` | `03-154`、`03-277`、`03-287` | PASS |
| 零初始化分配 `Arc/Rc::new_zeroed*` | `03-281`、`03-288`、`03-292` | PASS / 网关 500 |
| 地址语义、`retain_back`、`LazyCell::get` | `03-256`、`03-257`、`03-260`、`03-266` | PASS |
| `Box::take`、`Peekable::next_if_map`、`NumBuffer` | `03-254`、`03-255`、`03-283` | 网关 851 秒 500（`API_ERROR`） |
| 更多锁/RwLock 变体 | `03-275`、`03-301`、`03-302`、`03-305` | 128k 下 PASS 或 1/3 |
| 宏、金额格式化、稳定划分、最短路 | `03-150`、`03-232`、`03-006`、`03-248` | 500 / 挂起 / PASS |

## 结论

- 最终 10 道覆盖 9 类知识点，全部真实失败，不依赖 TIMEOUT；
- 网关约 14 分钟硬超时（851 秒 500），所以“20 分钟 baseline”对长思考题不可用；
- 若老师要求 5 类以上，当前 10 道完全满足。
