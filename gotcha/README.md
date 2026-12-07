# A 部分：出题

> 正式 10 道题、候选池、出题手册和判题工具都在这里。
> 逐题状态、基线证据先看 **`STATUS.md`**；交接说明看根目录 **`HANDOFF.md`**。

## 目录

```text
gotcha/
├── tasks/          # 正式 10 道题（B 按这 10 道开发 Harness）
├── candidates/     # 100+ 道实验候选（可替换 / 消融 / 研究）
├── archive/        # 10 道更早的候选（03-001 … 03-011）
├── STATUS.md       # 逐题状态：正解、基线结果、是否有效
├── PLAYBOOK.md     # “十种题型”和组合公式
├── playbook.json   # 机器可读词条
└── generate_task.py
```

正式 10 道：`03-008, 269, 279, 306, 330, 332, 335, 336, 337, 338`。
覆盖 9 类知识点：`TryLockError`、RwLock 降级/中毒、运算符 trait 矩阵、
`std::io::pipe`、`std::task::Wake`、Windows `share_mode`、
`AtomicUsize::try_update`、`TryFrom` 校验、迭代器 trait 矩阵。
12-07 128k 复测后移出的题（`170/268/304/318/319/322`）和更早的
`154/176/177/204/210/212/290/292/294/275/301/302/305` 都在 `candidates/`。

## 一道题的结构

```text
tasks/03-xxx/
  prompt.md        # 题面：只写模型需要知道的签名与要求
  Cargo.toml       # name = "task"；rust-version 按题目（1.91/1.92/1.98/1.100）
  src/lib.rs       # 正解（隐藏测试全绿）
  tests/hidden.rs  # 隐藏测试，use task::...;
  why.md           # AI 错在哪、什么概念、正确思路
  ai/              # 基线作答与判定（有证据的题才有）
    attempt-<tag>.rs
    result-<tag>.txt
```

## 基线证据怎么读

- 文件名里的 `<tag>` 是运行标签，例如 `p1`、`f1`、`s1`；
  同一道题的多个样本可以并行跑，不会互相覆盖。
- `result-<tag>.txt` 第一段是判定：
  `PASS` / `COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT` / `API_ERROR`。
- 有效题的标准：**3 次里至少 2 次** `COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT`；
  `API_ERROR` 是网络/网关问题，不计入翻车。

当前 10 道全部达标，覆盖 6 类知识点（见 `STATUS.md`）。
`03-254/255/283` 的失败是 300 秒 `TIMEOUT`，不是 token 截断。
详见 `STATUS.md`、`IDEAS.md`、`MEASUREMENT-2026-12-04.md`。

## 本地验证

```powershell
cd final\rbench

# 正解必须全绿
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-008-vec2-operator-matrix `
    ..\..\gotcha\tasks\03-008-vec2-operator-matrix\src\lib.rs

# 基线跑 1 次（并行时给不同 --tag）
$env:MIMO_API_KEY = "..."
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-008-vec2-operator-matrix --runs 1 --tag p1
```

`judge` 只跑 `tests/*.rs`，不会跑 AI 自己写在 `lib.rs` 里的单元测试。
`baseline` 只发 `messages / temperature / thinking / max_tokens`，
没有 tools、不会联网搜索；API key 只从环境变量读取。

## 出题红线

- 题面不能自相矛盾，不能故意漏信息；
- 不许要求 `unsafe`；
- 隐藏测试只能测题面明确写了的**行为**；
- 使用外部 crate 时，必须在 `prompt.md` 里写明版本（本批全部只用 std）；
- 一道题只考一个核心概念，但边界要覆盖全。

## 隐藏测试的常用武器

1. **返回标准库新类型**：`ExtractIf`、`TryLockError`、`GetDisjointMutError` 等，
   让实现不能自己包一层 `impl Iterator` / `Option` 混过去。
2. **边界值 + `catch_unwind`**：空输入、`NaN`、`INFINITY`、`-0.0`、`usize::MAX`。
3. **故意不实现 trait 的类型**：`NoClone` / `NoTraits`，在编译期抓偷偷加的 bound。
4. **`assert_send_sync::<T>()`**：零开销静态检查 `Send + Sync`。
5. **计数分配器**：`#[global_allocator]` 数堆分配次数，抓“零分配 / 只分配一次”。
6. **惰性语义**：`extract_if` 部分消费后 drop，检查未访问元素是否保留。

## 生成新题草稿

```powershell
python gotcha/generate_task.py --seed 20261202 --count 3
python gotcha/generate_task.py --seed 7 --count 1 --prefer livecode
```

输出到 `gotcha/generated/`（已 gitignore），每份包含 `brief.md` + `meta.json`。
生成的是**草稿**，还要补正解、隐藏测试、`why.md` 并跑基线。
