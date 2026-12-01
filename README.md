# 2026rust — Rust 系统开发实践期末大作业

> 3–4 人一组，A 出题 / B Harness / C 项目。
> 本仓库目前完成 **A 部分（出题）**，B、C 待组内讨论后继续。

## 目录

```text
2026rust/
├── gotcha/
│   ├── tasks/                 # A：10 道题（题目 / 正解 / 隐藏测试 / 基线记录）
│   │   ├── 03-001-overflow-average/
│   │   ├── …
│   │   └── 03-010-pair-sum-iterator/
│   └── README.md              # 题目格式与出题规范
├── final/
│   └── rbench/                # 判题工具：judge + baseline
│       ├── src/bin/judge.rs
│       └── src/bin/baseline.rs
├── AI_LOG/                    # 与 AI 的对话/过程记录（答辩备查）
└── README.md
```

## A 部分：10 道题

每道题一个目录，目录内固定 7 个文件：

```text
tasks/03-xxx/
  prompt.md        # 给模型看的题面：签名 + 要求
  Cargo.toml       # 包名固定为 task
  src/lib.rs       # 正解
  tests/hidden.rs  # 隐藏测试（use task::...）
  ai/attempt.rs    # 基线模型自动生成
  ai/result.txt    # 基线判定 + 输出
  why.md           # AI 错在哪、踩了什么概念
```

### 题目清单

| 编号 | 题目 | 主要概念 | 隐藏测试抓的 AI 毛病 |
| --- | --- | --- | --- |
| 03-001 | overflow-average | 整数溢出、边界值 | `sum::<i32>()` 在 `i32::MAX` 上溢出 panic |
| 03-002 | last-two-no-clone | 泛型约束、所有权 | 偷偷加 `T: Clone`，用下标 + `clone()` 搬元素 |
| 03-003 | thread-safe-counter | `Send`/`Sync`、并发 | 用 `Rc<Cell<u64>>`，单线程对但跨线程编不过 |
| 03-004 | single-allocation-join | 堆分配、容量预估 | `String::new()` 边 push 边扩容 |
| 03-005 | utf8-prefix | UTF-8、字符边界 | `&s[..n]` 按字节切，切到半个字符 panic |
| 03-006 | parse-ranges | `Result` 错误处理、边界 | `parse().unwrap()`、空项/反向区间处理错 |
| 03-007 | nan-safe-median | 浮点、`NaN`、排序 | `partial_cmp().unwrap()` 遇 `NaN` panic |
| 03-008 | collapse-spaces-cow | `Cow`、零拷贝 | 永远返回 `Cow::Owned`，无变化也分配 |
| 03-009 | ring-buffer | 泛型容器、容量边界 | 容量 0 时 `% 0` / 下标越界 panic |
| 03-010 | pair-sum-iterator | `Iterator`/`ExactSizeIterator` | `size_hint` 用默认值，`len()` 不精确 |

覆盖概念：整数溢出、泛型/trait bound、并发与 `Send`/`Sync`、堆分配与性能、
UTF-8、错误处理、浮点、`Cow` 借用、容器边界、迭代器协议 —— 共 10 类，满足“至少 5 类”。

## 判题工具（final/rbench）

A/B 共用的两条命令：

```powershell
cd final\rbench

# 1) 判任意一份 lib.rs（只跑 tests/ 下的隐藏测试）
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-001-overflow-average `
    ..\..\gotcha\tasks\03-001-overflow-average\src\lib.rs

# 2) 让基线模型直出（默认 1 次；A 验证需要 3 次）
$env:MIMO_API_KEY = "..."
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-001-overflow-average --runs 3
```

`baseline` 固定使用 `mimo-v2.6-pro`、`temperature = 1`、`thinking = enabled`，
system prompt 为「你是 Rust 程序员，只输出 lib.rs」，一次直出、不重试。
网关地址可用 `MIMO_BASE_URL` 覆盖，默认 `http://207.166.164.86:80/v1`。

> API key 只从环境变量 `MIMO_API_KEY` 读取，**不要写进仓库**。

### 没有课程网关时的替代方案

课程网关 `207.166.164.86:80` 不可达时，可以用小米开放平台（模型、参数一致）：

```powershell
$env:MIMO_BASE_URL = "https://api.xiaomimimo.com/v1"
$env:MIMO_MODEL    = "mimo-v2.6-pro"
```

官网的 `mimo-v2.6-pro` 默认开启 thinking，且深度思考下 temperature 会被强制为 1.0，
与作业要求的基线设置一致。注意这是“等价基线”，助教最终盲测仍以课程网关为准。
官网 key 在 `https://platform.xiaomimimo.com/` 申请（需要余额）。

## 出题有效性标准（来自第十一讲）

一道题算数需要同时满足：

1. 正解跑隐藏测试全绿；
2. 基线模型跑 3 次，至少 2 次翻车（`COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT`）；
3. `why.md` 讲清楚 AI 错在哪一行、踩的是哪个 Rust 概念、正确思路。

## 当前状态

- [x] 10 道题的正解：`judge` 全部 PASS
- [x] 10 道题的隐藏测试：对每组“典型 AI 坏实现”全部能抓住（编译错误或测试失败）
- [ ] 基线 3 次实测：**待校园网/VPN 恢复后运行**（网关当前不可达）
- [ ] 按实测结果补全 `why.md` 中的“AI 错在哪一行”
