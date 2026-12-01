# 技术报告

> Rust 系统开发实践 · 期末大作业
> 组员与分工：待填（A：出题；B：Harness；C：项目）

## 0. 总览

| 部分 | 内容 | 状态 |
| --- | --- | --- |
| A · 出题 | 10 道 Rust 题 + 隐藏测试 + 基线记录 | 题目与测试完成；基线待网关恢复后实测 |
| B · 解题 | 自动解题 Harness | 待讨论 |
| C · 项目 | 独立 workspace 项目 | 待讨论 |

## 1. A 部分：出题

### 1.1 目标

按第十一讲的标准，出 10 道“基线模型做不对”的 Rust 题。每道题必须：

1. 正解跑隐藏测试全绿；
2. 基线模型（`mimo-v2.6-pro`，`temperature = 1`，`thinking = enabled`）跑 3 次，
   至少 2 次翻车；
3. `why.md` 讲清楚 AI 错在哪一行、踩了什么 Rust 概念、正确思路。

### 1.2 题目设计

10 道题覆盖 10 类概念（要求至少 5 类）：

| 编号 | 题目 | 概念 | 隐藏测试抓的毛病 |
| --- | --- | --- | --- |
| 03-001 | overflow-average | 整数溢出、边界 | `sum::<i32>()` 溢出 panic |
| 03-002 | last-two-no-clone | 泛型约束、所有权 | 偷加 `T: Clone` |
| 03-003 | thread-safe-counter | `Send`/`Sync`、并发 | `Rc<Cell<u64>>` |
| 03-004 | single-allocation-join | 堆分配 | `String::new()` 反复扩容 |
| 03-005 | utf8-prefix | UTF-8 | `&s[..n]` 按字节切 |
| 03-006 | parse-ranges | `Result`、错误处理 | `parse().unwrap()` |
| 03-007 | nan-safe-median | 浮点、`NaN` | `partial_cmp().unwrap()` |
| 03-008 | collapse-spaces-cow | `Cow`、零拷贝 | 永远 `Owned` |
| 03-009 | ring-buffer | 容器、容量边界 | 容量 0 时 `% 0` |
| 03-010 | pair-sum-iterator | 迭代器协议 | `size_hint` 用默认值 |

出题时遵守的红线：题面不矛盾、不故意漏信息、不要求 `unsafe`、只测题面写了的
行为、外部 crate 锁版本（本批全部只用 std）。

### 1.3 隐藏测试的四类武器

1. **边界值 + `catch_unwind`**（03-001 / 03-005 / 03-006 / 03-007）：
   空输入、`i32::MAX/MIN`、`NaN`、`n = 0`、超长输入；用 `catch_unwind` 把 panic
   转成可报告的断言失败。
2. **故意不实现 trait 的类型**（03-002 / 03-009）：`NoClone` 让“偷偷加 bound”
   在编译期暴露。
3. **`assert_send_sync::<T>()`**（03-003）：空泛型函数，零开销静态检查 `Send + Sync`。
4. **计数分配器**（03-004 / 03-008 / 03-010）：`#[global_allocator]` 数堆分配次数，
   抓“恰好一次分配 / 不得分配”。

### 1.4 有效性验证（离线部分）

- 正解：10/10 `PASS`（`judge_all.ps1` / `check_a.ps1 -SkipBaseline`）。
- 反向验证：为每道题手写一份“典型 AI 坏实现”，`judge` 结果 10/10 被抓：
  - `COMPILE_ERROR`：03-002（`T: Clone`）、03-003（`Rc<Cell>` 非 `Send`/`Sync`）；
  - `TEST_FAIL`：其余 8 道（溢出 panic、多次分配、非字符边界、`unwrap` panic、
    `NaN` panic、永远 `Owned`、容量 0 panic、`size_hint` 默认值）。

这一步说明隐藏测试确实能抓住目标错误，而不是“正解能过、错解也能过”。

### 1.5 基线实测

工具：`final/rbench`（自实现，命令与 PPT 一致）。

```powershell
$env:MIMO_API_KEY = "..."
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-001-overflow-average --runs 3
```

> 2026-12-01：网关 `207.166.164.86:80` 直连超时、代理 502，暂时不可达。
> 恢复后运行 `check_a.ps1` 会自动跑 10 题 × 3 次并生成本节表格。
>
> 备选：小米开放平台（`https://api.xiaomimimo.com/v1`）同样提供 `mimo-v2.6-pro`，
> thinking 默认开启且 temperature 强制 1.0，可作为“等价基线”；
> 但课程 key 在官网是 401，需要单独申请官网 key，且最终盲测仍以课程网关为准。

| 题目 | run 1 | run 2 | run 3 | 是否有效（≥2 次翻车） |
| --- | --- | --- | --- | --- |
| 03-001 | 待测 | 待测 | 待测 | 待测 |
| … | | | | |

### 1.6 AI 错因分析

每道题的详细分析见 `gotcha/tasks/03-xxx/why.md`。共性可以归为四类：

1. **只测“正常值”**：`i32::MAX`、`NaN`、空输入、容量 0 这些边界不测就发现不了；
2. **用 `unwrap()` 绕过错误处理**：`parse`、`partial_cmp`、`Option` 上的 `unwrap`
   把可恢复错误变成 panic；
3. **改 API 换方便**：偷偷给泛型加 `Clone`、给结构体换成 `Rc`，单线程/单类型测试
   全过，但题面要求被破坏；
4. **忽略非功能约束**：分配次数、`size_hint` 精确性、零拷贝，这些“看不见”的
   约束是 AI 最容易漏的。

### 1.7 局限与改进

- 基线结果依赖真实网关，当前未能实测；恢复后若某题 3 次全过，需要在不违反
  “只测题面写了的”前提下加强边界，或换题。
- 隐藏测试对分配次数的测量依赖 `#[global_allocator]`，只在该测试 crate 生效，
  不影响题目正解。

## 2. B 部分：Harness（待填）

## 3. C 部分：项目（待填）

## 4. 分工（待填）

| 成员 | 负责 |
| --- | --- |
| | |
