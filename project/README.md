# TCanvas — 去中心化局域网终端协同无限画布与工作空间

> 2026 Rust 系统开发实践期末大作业（Part C）。采用 100% Safe Rust 编写，无需中心服务器、无需账号，同局域网多台设备通过共享 `--room <TOKEN>` 自动发现并实时协同编辑无限 2D 像素白板、浮动 Markdown/代码文档与嵌入式交互 PTY 终端。

详细操作教程、命令速查与常见问题请阅读：[用户使用手册（MANUAL.md）](./MANUAL.md)。

## 架构总览

```text
+-------------------------------------------------------------------------+
|                        tcanvas-cli (全屏 TUI 与状态机)                    |
|   ratatui 半块像素('▀')渲染 | Vim 模态 FSM | 鼠标拖拽移动与右下角缩放      |
+------------------------------------+------------------------------------+
                                     |
          +--------------------------+--------------------------+
          v                                                     v
+----------------------------------+  +-----------------------------------+
|      tcanvas-net (局域网 P2P)     |  |      tcanvas-pty (嵌入式终端)      |
| - UDP 局域网广播发现（每 2 秒）    |  | - portable-pty ($SHELL / /bin/sh) |
| - SHA-256 Token 握手鉴权          |  | - vt100::Parser ANSI 屏幕状态机   |
| - 长度前缀 TCP 帧编解码与心跳      |  | - 异步非阻塞输出流刷新             |
+----------------+-----------------+  +-----------------------------------+
                 |
                 v
+-------------------------------------------------------------------------+
|                    tcanvas-core (纯领域模型与 CRDT 内核)                  |
| - 稀疏 HashMap<(i64, i64), PixelCell> + Lamport LWW 无冲突合并           |
| - 浮动组件层（Text / Shell）与 Tombstone 删除墓碑防复活                   |
| - 围栏代码块词法高亮（Rust/Python/Bash/C）与 Markdown 表格自动对齐        |
| - .tcanvas JSON 序列化与原子落盘（先写 .tmp 再 rename）                   |
+-------------------------------------------------------------------------+
```

## 目录与 Crate 划分

```text
project/
├── Cargo.toml                  # Workspace 定义 + 全局 deny(unwrap_used, expect_used)
├── .github/workflows/ci.yml    # GitHub Actions CI（fmt / clippy / test）
├── README.md                   # 项目总览与快速开始
├── MANUAL.md                   # 完整中文用户使用手册
└── crates/
    ├── tcanvas-core/           # 纯领域模型、CRDT 合并逻辑、Markdown/高亮、.tcanvas 持久化
    ├── tcanvas-net/            # LAN UDP 发现、TCP 长度前缀传输、SHA-256 鉴权与节点管理
    ├── tcanvas-pty/            # portable-pty + vt100 伪终端封装
    └── tcanvas-cli/            # clap CLI、ratatui 全屏界面、Vim 模态状态机与防抖存盘
```

## 快速开始

### 环境要求

- Rust 1.75+（推荐最新 stable 工具链）
- 支持 24-bit TrueColor 与鼠标事件的现代终端（如 iTerm2、WezTerm、Alacritty、Windows Terminal、VS Code 内置终端等）

### 安装与直接运行（推荐）

只需执行一次本地安装，即可在任意终端目录直接运行 `tcanvas`：

```bash
cd project
cargo install --path crates/tcanvas-cli --locked

# 节点 A（Alice）启动并创建/加入房间
tcanvas --room my-team-room --name Alice

# 同局域网下的节点 B（Bob）使用相同 --room Token 加入（默认通过 UDP 9527 自动发现）
tcanvas --room my-team-room --name Bob

# 可选：自定义本地持久化文件，或在跨网段/本机双开时直接指定对端 TCP 地址
tcanvas --room my-team-room --name Bob --file ./bob.tcanvas --connect 127.0.0.1:<TCP_PORT>
```

> 若在开发调试阶段不想重新安装，也可以继续使用 `cargo run -p tcanvas-cli -- --room <TOKEN> --name <USER_NAME>`。

## 核心特性与工程规范

1. **半块双倍垂直分辨率白板**：每个终端字符格使用 Unicode 上半块 `'▀'` 同时映射上下两个世界像素（前景色为上像素，背景色为下像素），解决终端字符 2:1 高宽比问题。
2. **数学收敛的 CRDT 合并**：像素与浮动组件均采用 `(lamport_ts, node_id)` 全序 LWW 规则合并，配合组件删除 Tombstone，保证任意乱序到达或断线重连后多端最终一致。
3. **零 `unwrap()` / `expect()`**：在 workspace `Cargo.toml` 中通过 `[workspace.lints.clippy]` 强制拒绝 `unwrap_used` 与 `expect_used`，所有 crate 均使用 `thiserror` 显式错误枚举。
4. **主机共享 Shell 安全门禁**：访客执行 `:new shell @host` 时绝不静默执行，房主底部状态栏会弹出黄色安全确认横幅，必须按下 `Y` 明确授权后才会创建共享 PTY，且房主可随时按 `Ctrl+K` 一键终止全部本地共享 Shell。
5. **无外网离线确定性测试**：`tcanvas-core` 零网络/TUI 依赖；`tcanvas-net` 通过 `FrameTransport` Trait 抽象，在 `tokio::io::duplex` 与 `tokio::test(start_paused = true)` 下完成错误 Token 拒绝与双节点同步测试。

## 常用快捷键速查

| 模式 | 按键 / 操作 | 说明 |
| --- | --- | --- |
| 任意模式 | `Esc` | 返回命令模式（Shell 模式下 250ms 内双击 `Esc` 向内部终端发送 `\x1b`） |
| 命令模式 | `w` / `a` / `s` / `d` 或方向键 | 平移无限画布视口 |
| 命令模式 | `:` | 输入底栏命令（`:new text`、`:new shell`、`:new shell @host`、`:color`、`:brush`、`:bg`、`:goto`、`:save`、`:quit`） |
| 命令模式 | `c` | 进入画布涂鸦模式 |
| 命令模式 | `Tab` / `Enter` / `i` / `Backspace` | 轮换选中组件 / 进入编辑或终端模式 / 删除选中组件 |
| 命令模式 | 鼠标左键拖拽标题栏 / 右下角 `◢` | 移动组件 / 缩放组件大小 |
| 画布模式 | `1`–`8` / `[` `]` / 鼠标左键 / 右键 | 切换预设颜色 / 调整笔刷大小 / 绘制 / 擦除 |
| 文本模式 | `Ctrl+F` | 自动对齐当前文本框内的 Markdown 管道表格 |
| 全局安全 | `Ctrl+K` | 立即终止本机托管的所有共享 Shell |

完整交互说明请查看 [MANUAL.md](./MANUAL.md)。

## 本地质量检查与测试

```bash
cd project
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings -W clippy::unwrap_used
cargo test --workspace
```
