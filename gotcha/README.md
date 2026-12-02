# A 部分：出题

## 目录

- `tasks/`：当前 10 道题（`03-101` … `03-110`），需要 **rustc >= 1.91**。
- `archive/`：之前的 11 道候选（`03-001` … `03-011`），可作替换/参考。
- `PLAYBOOK.md`：从 benchmark 失分模式总结的“十种题型”和组合公式。
- `playbook.json`：机器可读词条（题型 / 概念 / 约束 / 边界组 / 版本漂移 / 算法族）。
- `generate_task.py`：按种子随机组合词条，生成高难度题草稿。

```powershell
python gotcha/generate_task.py --seed 20261202 --count 3
```

输出到 `gotcha/generated/`（已 gitignore），每份包含 `brief.md` + `meta.json`。

## 一道题的结构

```text
tasks/03-xxx/
  prompt.md        # 题面：只写模型需要知道的签名与要求
  Cargo.toml       # name 必须是 task；外部 crate 必须锁版本
  src/lib.rs       # 正解（隐藏测试全绿）
  tests/hidden.rs  # 隐藏测试，use task::...;
  ai/attempt.rs    # baseline 自动生成
  ai/result.txt    # baseline 自动生成
  why.md           # AI 错在哪、什么概念、正确思路
```

## 出题红线

- 题面不能自相矛盾，不能故意漏信息；
- 不许要求 `unsafe`；
- 隐藏测试只能测题面明确写了的**行为**；
- 使用外部 crate 时，必须在 `prompt.md` 里写明版本；
- 一道题只考一个核心概念，但边界要覆盖全。

## 隐藏测试的常用武器

1. **返回标准库新类型**：`ExtractIf`、`TryLockError`、`GetDisjointMutError` 等，
   让实现不能自己包一层 `impl Iterator` / `Option` 混过去。
2. **边界值 + `catch_unwind`**：空输入、`NaN`、`INFINITY`、`-0.0`、`usize::MAX`。
3. **故意不实现 trait 的类型**：`NoClone` / `NoTraits`，在编译期抓偷偷加的 bound。
4. **`assert_send_sync::<T>()`**：零开销静态检查 `Send + Sync`。
5. **计数分配器**：`#[global_allocator]` 数堆分配次数，抓“零分配 / 只分配一次”。
6. **惰性语义**：`extract_if` 部分消费后 drop，检查未访问元素是否保留。

## 本地验证

```powershell
cd final\rbench

# 正解必须全绿
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-101-as-chunks `
    ..\..\gotcha\tasks\03-101-as-chunks\src\lib.rs

# 基线 3 次
$env:MIMO_API_KEY = "..."
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-101-as-chunks --runs 3
```

`judge` 只跑 `tests/*.rs`，不会跑 AI 自己写在 `lib.rs` 里的单元测试。
