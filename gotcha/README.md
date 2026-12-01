# A 部分：出题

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
- 隐藏测试只能测题面明确写了的Behavior；
- 使用外部 crate 时，必须在 `prompt.md` 里写明版本；
- 一道题只考一个核心概念，但边界要覆盖全。

## 隐藏测试的四个常用武器

1. **边界值 + `catch_unwind`**：空输入、`i32::MAX/MIN`、`NaN`、`n = 0`；
2. **故意不实现 trait 的类型**：`NoClone` / `NoDebug`，在编译期抓偷偷加的 bound；
3. **`assert_send_sync::<T>()`**：空函数 + 泛型约束，零开销静态检查 `Send + Sync`；
4. **计数分配器**：`#[global_allocator]` 数堆分配次数，抓“只分配一次 / 不得分配”。

## 本地验证

```powershell
cd final\rbench

# 正解必须全绿
cargo run --release --bin judge -- ..\..\gotcha\tasks\03-001-overflow-average `
    ..\..\gotcha\tasks\03-001-overflow-average\src\lib.rs

# 基线 3 次
cargo run --release --bin baseline -- ..\..\gotcha\tasks\03-001-overflow-average --runs 3
```

`judge` 只跑 `tests/*.rs`，不会跑 AI 自己写在 `lib.rs` 里的单元测试。
