# 概念覆盖对照

> 这张表专门回答 PPT 的“10 道至少覆盖 5 类概念”。
> 需要区分两种口径：**任务内容覆盖** 和 **实际失败根因覆盖**。
> 公开 benchmark 的参考见 `BENCHMARKS.md`。

## 宽松口径：按任务内容算

| 概念类 | 题 | 说明 |
| --- | --- | --- |
| 文件锁 / 错误类型 | `03-170`、`03-176`、`03-177`、`03-204`、`03-210`、`03-212` | `File::try_lock*` + `TryLockError` |
| 文件元数据 / 时间 | `03-154` | `FileTimes` / `File::set_times` 的时序契约 |
| 并发锁降级 / 关联函数 | `03-290` | `RwLockWriteGuard::downgrade` 原子降级 |
| 智能指针 / 零初始化分配 | `03-292` | `Arc<[T]>::new_zeroed_slice`、`Rc::new_zeroed` |
| 零分配格式化 / 栈缓冲 | `03-294` | `fmt::from_fn`、`NumBuffer::format_into` |

按这个口径，10 道题覆盖 **5 类**。

## 严格口径：按“AI 实际翻车根因”算

| 失败根因 | 题 | 数量 |
| --- | --- | --- |
| `TryLockError` 类型/错误分支 | `03-170`、`03-176`、`03-177`、`03-204`、`03-210`、`03-212` | 6 |
| `FileTimes` 时序 | `03-154` | 1 |
| `RwLockWriteGuard::downgrade` 关联函数 | `03-290` | 1 |
| `Arc<[T]>::new_zeroed_slice` / `Rc::new_zeroed` | `03-292` | 1 |
| `fmt::from_fn` / `NumBuffer::format_into` | `03-294` | 1 |

按这个口径，有 **5 类独立失败根因**，满足“5 类概念都让 AI 翻车”的严格解释。

## 已尝试但还没补上的方向

| 方向 | 题 | 结果 |
| --- | --- | --- |
| 原地稳定划分 / 零分配 | `03-230`、`03-006` | `03-230` 16k PASS；`03-006` 8k 截断 |
| `Path` 文件名前缀 | `03-231`、`03-222` | `03-231` 8k PASS；`03-222` 截断 |
| `Formatter` / 金额格式化 | `03-232`、`03-002` | 8k/16k thinking 截断 |
| 运算符 trait 矩阵 | `03-008` | 1/3 翻车 |
| 宏 / 字段投影 | `03-150` | 32k 网关超时 |
| 区间加 / 区间最小值 | `03-153` | 16k PASS |
| `Waker` 所有权 | `03-124` | 1/4 翻车 |
| `RefCell` 忙时返回错误 | `03-240` | 8k **PASS** |
| `Mutex` 中毒恢复 | `03-241` | 8k **PASS** |
| handler 借用局部变量 | `03-242` | 8k **PASS** |
| `Rc<RefCell>` 递归更新 | `03-243` | 8k **PASS** |
| `Condvar` 虚假唤醒 | `03-244` | 8k **PASS** |
| GAT / lending iterator | `03-245` | 8k **PASS** |
| 手写 `Future` / `Pin` | `03-246` | 8k **PASS** |
| Windows `OsString` 宽字符 | `03-247` | 8k **PASS** |
| 最短路 + 负环 + 大规模计时 | `03-248` | 8k/16k/32k 都是 `finish_reason=length`、`content=null`；模型把预算花在算法权衡上 |

“题面不提生命周期/借用/poison，让模型自己想”这个方向试过了；
模型对 `try_borrow_mut`、`clear_poison`、`while` 等待、先 clone 子节点再递归
这些标准写法都很熟，5 道全部一次 PASS。

## 结论

- 如果老师按**题面覆盖的概念**检查，最终 10 道覆盖 5 类；
- 如果老师按**实际失败根因**检查，最终 10 道也有 5 类独立根因；
- 当前网关对长题（8k/16k/32k）经常 `finish_reason=length` 或 `SocketException`，这是补题的主要阻塞。

## 2026-12-03 23:20 候选题补充记录（已合并晋级）

> 创建时间：2026-12-03 晚间；创建人：黎行健
> 合并时间：2026-12-03；已并入 `gotcha/tasks/`，替换
> `03-112` / `03-122` / `03-197`（移回 `gotcha/candidates/`）。

已新增并完成 `mimo-v2.6-pro` 基线验证的 3 个全新独立翻车根因（均满足 ≥ 2/3 有效翻车且正解 `PASS`）：

1. `03-290-rwlock-downgrade`：**并发锁降级与 `DerefMut` 关联函数**（`3/3` 翻车：`guard.downgrade()` `E0599` / 误判 std 不支持而 `unimplemented!()`）；
2. `03-292-arc-zeroed-uninit`：**智能指针与 `MaybeUninit` 单次零初始化分配**（`2/2` 有效翻车：`Arc::<u64>::new_zeroed_slice` 误将切片 DST 关联函数写成元素泛型 `E0599`）；
3. `03-294-fmt-from-fn-numbuf`：**零分配格式化与栈缓冲**（`2/2` 有效翻车：编造 `FromFn::new`、`NumBuffer::clear/write_str/as_str/as_mut_bytes` 等不存在方法 `E0599`）。

若队长审查后将以上 3 题换入 `gotcha/tasks/` 替代 3 道重复的 `TryLockError` 变体，按**实际失败根因**严格口径即可覆盖 **5 类不重复的 Rust 核心概念**。（已完成：替换 `03-112` / `03-122` / `03-197`。）
