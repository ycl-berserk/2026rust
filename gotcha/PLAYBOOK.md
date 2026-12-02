# A 出题手册：从 benchmark 失分模式组合高难度题

> 目标不是“自己想一个坑”，而是：**从权威 benchmark 的失分模式里抽一个题型，
> 叠加 Rust 概念、约束、边界组，随机组合成一道 `lib.rs + hidden tests` 的题。**
>
> 机器可读词条在 `playbook.json`；生成器是 `generate_task.py`。

## 1. 十种题型（“xx 型”）

| ID | 题型 | 来自 | 典型失分 | A 里的形状 | 隐藏测试怎么打 |
| --- | --- | --- | --- | --- | --- |
| `evalplus` | EvalPlus 型：边界地狱 | HumanEval+ / MBPP+ | 样例过，边界错 | 解析 / 格式化 / 数值函数 | 空输入、极值、溢出、NaN、Unicode、重复、超长，20–40 条 |
| `livecode` | LiveCodeBench 型：难题 WA | LiveCodeBench / Codeforces | 算法逻辑错，Wrong Answer | 一个算法函数（DP/贪心/图/二分） | 小数据暴力对拍 + 大数据 + 构造反例 |
| `bigcode` | BigCodeBench 型：多 API 组合 | BigCodeBench | 漏 import、库版本漂移、多调用组合错 | 一个函数组合 3–5 个 std API + 错误处理 + 精确输出 | 临时文件、CRLF、非法 UTF-8、权限、格式断言 |
| `cruxeval` | CRUXEval 型：执行语义 | CRUXEval | 别名、可变对象、负下标、循环边界 | 小解释器 / 状态机 / 栈 VM | 参考实现随机生成程序，逐条比对输出/错误 |
| `swe` | Rust-SWE 型：模块契约 | Rust-SWE-bench | 跨函数不一致、局部修复破坏别处 | 一个 trait + 2–3 个实现 + 组合函数 | 集成测试：不同实现满足同一组不变量 |
| `drift` | 版本漂移型：旧 API 签名 | Rust 1.89–1.91 | 用旧签名/旧返回类型 | 题面只写行为，签名强制新类型 | 旧签名编译失败；新 API 才能过 |
| `zeroalloc` | 零分配 / 复杂度型 | EvalPerf / 性能约束 | 随手 `Vec`/`sort`/`clone` | 原地算法 / 稳定排序 / 去重 | 全局分配器计数、比较计数、黑盒计时 |
| `concurrency` | 并发 / 重入型 | Rust 并发坑 | `Rc<RefCell>`、持锁回调、死锁 | 线程安全注册表 / 计数器 / 队列 | `assert_send_sync`、回调里再订阅、锁中毒、递归 emit |
| `ffi` | FFI / 布局型 | repr(C) / 序列化 | 默认布局、padding、端序 | 结构体 + `to_bytes/from_bytes` | `size_of`、`offset_of`、精确字节 |
| `unicode` | Unicode / 格式化型 | UTF-8 / Formatter | 按字节切、漏 ZWJ、忽略 width | grapheme 截断 / JSON 转义 / Display | 组合符、ZWJ、CRLF、代理对、width/fill/align |

## 2. 组合公式

一道高难度题 = 下面五组各抽 1–2 个：

```text
题型（archetype）
× Rust 概念（concept）
× 硬约束（constraint）
× 边界组（edge group）
× 可选的版本漂移 / 算法族
```

例如：

```text
evalplus × 浮点语义 × 零分配 × NaN/-0/INF
→ 实现一个零分配的 f64 统计函数，必须正确处理 NaN/-0/INF，并返回精确的错误偏移

livecode × 贪心 × 大输入 × 反例构造
→ 实现一个区间调度/加油问题，隐藏测试含暴力对拍和卡贪心的反例

bigcode × 文件 IO × 错误处理 × CRLF/非法 UTF-8
→ 实现一个读取配置文件并汇总的纯函数，精确处理编码/换行/错误
```

## 3. 难度旋钮

模型 3/3 全过时，按优先级加：

1. **增加独立规则数**：从 5 条加到 10–12 条，每条都可判定；
2. **增加边界组**：把 `NaN/-0/INF`、`CRLF`、`usize::MAX`、重复索引都塞进去；
3. **增加硬约束**：零分配、O(1) 空间、`Send+Sync`、不得 `Clone`、稳定；
4. **改成版本漂移**：题面只写行为，签名强制 1.89–1.91 的新类型/新签名；
5. **换成更难算法族**：贪心 → 反例多的贪心；DP → 树形/状压/数位 DP；图 → SCC/2-SAT/匹配。

不要用“题面没写但测试里要求”的方式加难，那是坑人，不算考倒。

## 4. 公平性红线

- 题面不能矛盾、不能故意漏信息；
- 不许要求 `unsafe`；
- 隐藏测试只测 `prompt.md` 写了的；
- 外部 crate 必须在题面写版本；
- `Cargo.toml` 的 `rust-version` 要写清楚；
- 正解必须先全绿。

## 5. 验证流程

```powershell
cd final\rbench
cargo run --release --bin judge -- ..\..\gotcha\tasks\<task> ..\..\gotcha\tasks\<task>\src\lib.rs
$env:MIMO_API_KEY = "..."
cargo run --release --bin baseline -- ..\..\gotcha\tasks\<task> --runs 3
```

判定：`PASS` 不算；`COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT` 算。
3 次里至少 2 次算，才是一道有效题。

## 6. 参考 benchmark

- **EvalPlus / HumanEval+**：80× 测试，pass@k 掉 19–29 个点；
- **LiveCodeBench**：防污染、持续收集；难题档 pass@1 约 30–40%，失败以 WA 为主；
- **BigCodeBench**：1140 题、139 库、多 API 组合；强模型 Complete ~60%、Instruct <50%；
- **CRUXEval**：执行推理；强模型输出预测约 63–67%；
- **Rust-SWE-bench**：500 个真实 Rust issue；2026 最好 agent 约 28.6%；
- **MultiPL-E (Rust)**：Rust 通过率明显低于 Python；
- **SWE-bench Verified**：2026 有污染/测试错误争议，参考其“定位+跨文件+回归”失败模式即可。

## 7. 生成器

```powershell
python gotcha/generate_task.py --seed 20261202 --count 3
```

输出到 `gotcha/generated/<seed>-<i>-<slug>/brief.md`，包含：

- 组合结果；
- `prompt.md` 草稿；
- 隐藏测试清单；
- 难度旋钮；
- 公平性检查。
