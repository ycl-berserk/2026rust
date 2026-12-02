# C 部分：独立项目

> 目标：一个真正有工程量的 Rust 项目，**独立于 B 的 Harness**，不能拿 Harness 直接充当 C。

## 硬性要求（来自第十一讲）

1. Cargo workspace，至少 2 个 crate（例如 `core` + `cli`）；
2. `cargo test --workspace` 有意义的测试，CI 全绿；
3. 错误处理用 `Result`，不随手 `unwrap()`；
4. 至少一处并发（线程 / rayon / async）；
5. README：怎么跑、架构图、每人做了什么；
6. `cargo clippy --workspace --all-targets -- -D warnings` 0 警告。

建议 1500+ 行有效 Rust，有完整模块划分和核心算法/协议。

## 建议目录

```text
project/
├── Cargo.toml                # [workspace]
├── crates/
│   ├── core/                 # 库
│   └── cli/                  # 命令行
├── .github/workflows/ci.yml
└── README.md
```

## 本地检查

```powershell
cd project
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## 边界

- 不要修改 `gotcha/`（A 的题）和 `harness/`（B 的代码）；
- 不要复用 B 的 Harness 代码作为 C 的主体；
- 共享的 `final/rbench` 如果要改，先在群里说，避免和 B 冲突。
