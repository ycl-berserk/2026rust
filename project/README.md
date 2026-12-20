# TCanvas — 本地优先、去中心化局域网 P2P 无限画布协同工作空间

> 2026 Rust 系统开发实践期末大作业（Part C）。采用 **100% Safe Rust** 核心后端 + **React 19 / TypeScript / Tailwind v4** 无限画布前端构建；无需中心服务器、无需云账号，同局域网多台设备（Windows / WSL / Linux / macOS / 鸿蒙平板与手机浏览器）通过共享 `--room <TOKEN>` 自动发现并实时协同使用 **无限画布自由涂画（矢量笔迹 + TUI 方形像素双向同步）、交互式终端（PTY）、Markdown 文档、代码文件、图片、非破坏性评审评论与房间聊天**，同时完整兼容经典全屏终端 **TUI（`tcanvas-cli`）**。

详细操作教程、设置项说明、跨设备入房指南与快捷键速查请阅读：[用户使用手册（MANUAL.md）](./MANUAL.md)。

---

## 架构总览

```text
+-----------------------------------------------------------------------------+
|       无限画布桌面 / Web 前端 (project/frontend: React + Vite + xterm.js)      |
|  高清矢量自由涂画 | Terminal(ANSI彩色) · Markdown(所见即所得/源码) · Code · Image|
|  非破坏性评论 | 房间聊天 | 实时光标 · 屏外指向 · Sync(同步滚动) · Follow(跟随) |
+--------------------------------------+--------------------------------------+
                                       | HTTP/1.1 + SSE + 静态托管 (0.0.0.0:9528)
                                       v
+--------------------------------------+--------------------------------------+
|   tcanvas-desktop (本地桥接与托管)    |      tcanvas-cli (经典全屏 TUI)       |
| - 零额外依赖 tokio HTTP/SSE 桥接服务  | - ratatui 半块像素('▀') 2D 像素白板   |
| - 每秒检查房间变更，后台写盘并重试     | - Vim 模态 FSM (COMMAND/CANVAS/TEXT)  |
| - 终端会话重连、历史快照与退出状态     | - 与桌面端共享同一套局域网 P2P 协议    |
+------------------+-------------------+------------------+-------------------+
                   |                                      |
         +---------+--------------------------------------+---------+
         v                                                          v
+-----------------------------------+  +--------------------------------------+
|       tcanvas-net (局域网 P2P)     |  |        tcanvas-pty (跨平台伪终端)     |
| - UDP 局域网广播发现 (每 2 秒)     |  | - portable-pty (PowerShell/zsh/bash) |
| - 同机回环自动发现 + TCP 直连回退  |  | - vt100::Parser (1000 行回滚状态机)  |
| - SHA-256 Token 握手 + TCP_NODELAY |  | - 256 KiB 原始 ANSI 字节环形缓冲流   |
| - 跨端原始 ANSI 彩色流 / 光标 / 聊天|  | - 跨端同步输入转发与实时色彩保真      |
+-----------------+-----------------+  +--------------------------------------+
                  |
                  v
+-----------------------------------------------------------------------------+
|                    tcanvas-core (纯领域模型与 CRDT 内核)                     |
| - 稀疏 PixelCell + VectorStroke(矢量笔迹) + 浮动组件 + Lamport LWW 无冲突合并 |
| - 非破坏性 WidgetComment 集合并集 + Tombstone 删除墓碑防复活                 |
| - Bresenham 插值 + 围栏代码块高亮 + Markdown 表格对齐 + .tcanvas 原子落盘    |
+-----------------------------------------------------------------------------+
```

---

## 目录与 Crate 划分

```text
project/
├── Cargo.toml                  # Rust Workspace（5 个 crate）+ 全局 deny(unwrap_used, expect_used)
├── .gitignore                  # 忽略 target/、*.tcanvas、node_modules/、dist/ 等非源码产物
├── .github/workflows/ci.yml    # GitHub Actions CI（fmt / clippy / test）
├── README.md                   # 项目总览与快速开始
├── MANUAL.md                   # 完整中文用户使用手册
├── crates/
│   ├── tcanvas-core/           # 纯领域模型、CRDT 无冲突合并、评论、Markdown 对齐、原子持久化
│   ├── tcanvas-net/            # LAN UDP 发现、TCP 长度前缀帧传输、SHA-256 鉴权、同步/聊天/ANSI流
│   ├── tcanvas-pty/            # portable-pty 跨平台终端 + vt100 屏幕状态机 + 原始 ANSI 缓冲流
│   ├── tcanvas-desktop/        # tokio HTTP/SSE 桥接、静态前端托管、Tauri v2 配置与本地文件原子写回
│   └── tcanvas-cli/            # clap CLI、ratatui 全屏 TUI 与 Vim 模态状态机
└── frontend/                   # React 19 + TypeScript + Tailwind v4 + CodeMirror 6 + TipTap + xterm.js
    ├── package.json
    ├── vite.config.ts
    └── src/
        ├── App.tsx             # 无限画布状态、SSE 实时水合、P2P 光标/Follow/Sync 协同调度
        ├── hooks/              # useSmoothCamera（阻尼缩放/平移、防浏览器缩放冲突、触控捏合）
        ├── lib/                # bridge（Rust API/SSE）、ptyBus、widgetCodec、platform（跨端兼容）
        └── components/         # TopHud、BottomDock、CanvasWindow、widgets/、CommentDrawer、RoomChatPanel 等
```

---

## 快速开始

### 环境要求

- **Rust**：1.75+（推荐最新 `stable` 工具链）
- **Node.js / pnpm**（仅首次构建前端需要）：Node 20+、`pnpm` 9+（或 `npm`）
- **浏览器**：任意现代浏览器（Chrome / Edge / Safari / 华为浏览器），同局域网其他设备**无需安装 Rust 或 Node**

### 首次使用前准备（只需做一次）

1. 构建前端静态资源：
   ```bash
   cd project/frontend
   pnpm install
   pnpm run build
   ```
2. 安装（或更新）统一命令行工具 `tcanvas`（默认 Web 模式，支持 `--mode tui` / `--tui`）：
   ```bash
   cd project
   cargo install --path crates/tcanvas-cli --locked --force
   ```
   > 若之前安装过旧版 `tcanvas`，必须带上 `--force` 覆盖更新，否则可能仍为旧的仅 TUI 版本；同局域网只通过浏览器访客链接加入的队友**无需**执行上述准备。

### 方式一：启动无限画布 Web / 桌面协同工作空间（推荐）

完成上方准备后，可在任意目录直接运行 `tcanvas`：

```bash
# 默认启动无限画布 Web 端（可在任意目录运行）
tcanvas --room my-team-room --bind 127.0.0.1

# 也可以显式指定模式或端口
tcanvas --mode web --room my-team-room --port 9528
tcanvas --mode tui --room my-team-room --name 小林   # 或 tcanvas --tui --room my-team-room --name 小林
```

> 如未全局安装，也可继续使用 `cargo run -p tcanvas-cli -- --room my-team-room --bind 127.0.0.1` 或 `cargo run -p tcanvas-desktop -- --room my-team-room --bind 127.0.0.1`。

打开 [本机画布](http://127.0.0.1:9528/)，输入昵称进入房间。点右上角头像可以改名。浏览器会记住昵称，也可通过 `--name` 预设本机节点的昵称。

#### 3. 局域网其他人如何加入？

点左上角「邀请」，两种方式都需要设备之间的网络可达。

- **已安装应用**　点「邀请」→「客户端」，把房间口令或启动命令发给队友。对方在自己的 `project/` 运行上方命令，用同一口令启动并在自己的浏览器打开本机画布。若未自动发现，点齿轮，在 **Connect LAN Peer** 输入对端的 P2P 地址并点 **Dial**。
- **只有浏览器**　房主在可信网络中改用 `--bind 0.0.0.0` 启动。终端会分别输出 `web=http://127.0.0.1:9528`（房主本机打开，不要直接打开 `0.0.0.0`）和 `lan=http://<局域网IP>:9528/?guest=1`（队友浏览器直接访问）。也可以在页面点「邀请」→「浏览器」复制链接（若探测的 IP 不对，可点「自定义地址」修改）。网页访客能操作房主的文件和终端，无需另输口令。请勿在公共网络开放。

WSL 默认 NAT 下仅改监听地址可能仍无法从其他设备访问。参见[入房与 WSL 说明](./MANUAL.md)。

> 若前端处于开发调试模式（热更新），可在 `project/frontend` 运行 `pnpm run dev`（访问 `http://localhost:1420`），前端会自动连接本地 `127.0.0.1:9528` Rust 桥接服务（支持 `?bridge=9529` 切换后端端口）。

### 方式二：运行经典全屏终端 TUI（`tcanvas --tui`）

`tcanvas` 的 TUI 模式与 Web 模式共用相同的 P2P 协议与背景画布，可实时双向互通：

```bash
# 节点 A
tcanvas --tui --room my-team-room --name 小林
# 节点 B
tcanvas --mode tui --room my-team-room --name 小周
```

### 如何安全退出

- **Web / 桌面端**：仅关闭浏览器标签页不会删除画布内容或停止服务；如需彻底关闭本机节点，在运行 `tcanvas` / `tcanvas-desktop` 的终端按 **`Ctrl+C`**，后端会自动将最新画布、涂鸦与组件快照原子保存至 `.tcanvas` 后退出。
- **TUI 端**：按 **`Esc`** 回到命令模式，输入 **`:quit`**（或 **`:q`**）回车，自动保存并恢复终端后退出。

---

## 核心特性与工程规范

1. **无限平滑画布与自由涂画（Web/桌面 + TUI 双向实时同步）**：
   - **Web / 桌面端**：点击底部工具坞画笔图标或按 `B`（画笔）/ `E`（橡皮擦）即可在画布任意空白区域自由涂画，基于 HTML5 Canvas 二次贝塞尔曲线渲染高清抗锯齿矢量笔迹（`VectorStroke`），支持 8 种预设色 + 自定义调色板、4 档粗细（`S/M/L/XL`）、`Ctrl/⌘+Z` 撤销与一键清空。
   - **TUI 端**：命令模式下按 `c` 或输入 `:canvas` 进入画布涂鸦模式，左键拖拽绘制 1:1 方形像素（Bresenham 直线插值防断笔）、右键擦除、`1`–`8` 换色、`[`/`]` 调笔刷大小。
   - **跨端互通**：Web/桌面端绘制的矢量笔迹会自动光栅化为 `SetPixelsBatch` 同步给 TUI 端显示；TUI 端绘制的稀疏像素也会实时渲染在 Web/桌面端背景层并支持橡皮擦除。
   - **防缩放冲突与边缘指向**：非被动 capture 阶段拦截 `Ctrl+滚轮` / 触控板捏合 / 键盘缩放，彻底避免与浏览器页面缩放冲突；屏外协作者通过边缘动态指向标签一键跳转。
2. **四大实时协同组件**：
   - **Terminal（PTY）** 使用 `@xterm/xterm` 显示实时终端。只刷新网页可以接回仍在运行的会话。重启宿主后保留只读的最后一屏，可在新窗口启动 Shell，不会在别人的历史窗口里执行命令。
   - **Markdown**：`Render`（所见即所得直接编辑）↔ `Source`（源码编辑 + `Ctrl+F` 表格自动对齐 + Diff 对比）双模式切换；支持挂载本机文件并原子写回本地磁盘。
   - **Code**：CodeMirror 6 直接编辑、多语言语法高亮、点击行号打锚点、支持挂载本地源码文件与原子保存。
   - **Image**：支持拖拽文件与 `Ctrl+V` 剪贴板贴图、多人图片定位图钉（Pins）与本地下载保存。
3. **非破坏性评审评论 & 局域网房间聊天**：可对任意窗口发表/解决评论（绝不改动原内容），并内置去中心化 P2P 房间文字聊天。
4. **清晰的三层协同控制**：内容编辑通过 CRDT 始终全员实时同步；单窗口标题栏 **`Sync`** 控制是否同步该窗口的滚动条位置（默认关闭，各自独立阅读）；右上角 **`Follow`** 一键跟随队友的画布镜头与滚动位置。
5. **零 `unwrap()` / `expect()` 与安全门禁**：`Cargo.toml` 全局强制 `unwrap_used = "deny"` 与 `expect_used = "deny"`；远端申请宿主机共享 Shell（`@host`）必须经宿主机显式授权，且房主随时可按 `Ctrl+Shift+K`（TUI 为 `Ctrl+K`）一键熔断全部本机共享终端。
6. **无外网离线确定性测试**：`tcanvas-core` 零网络/UI 依赖；`tcanvas-net` 通过 `FrameTransport` Trait 抽象在 `tokio::io::duplex` 上完成错误 Token 拒绝与双节点收敛测试。

---

## 常用快捷键速查

### 无限画布 Web / 桌面端

| 操作 | 快捷键（Windows/Linux · macOS） | 说明 |
| --- | --- | --- |
| 打开命令面板 | `Ctrl+K` · `⌘K` | 快速创建组件、跳转、执行指令 |
| TUI 命令模式 | `:`（空画布焦点） | 打开预填 `:` 的命令栏（兼容 `:new shell`、`:new md`、`:goto` 等） |
| 保存当前文件到本地 | `Ctrl+S` · `⌘S` | 将挂载的 Markdown / Code 原子写回本机磁盘 |
| 缩放画布 | 滚轮 / `Ctrl+滚轮` / `Ctrl +` `-` `0` | 平滑缩放画布（不触发浏览器页面缩放，HUD 固定） |
| 平移画布 | 拖拽空白画布 / `Space`+拖拽 / `WASD` / 方向键 | 在无限 2D 画布上自由漫游 |
| 自由画笔 / 橡皮擦 | `B`（画笔） / `E`（橡皮擦） / `V`（选择） | 在背景画布自由涂鸦、选色/调粗细、`Ctrl/⌘+Z` 撤销与擦除（与 TUI 双向实时同步） |
| 轮换 / 删除窗口 | `Tab` / `Delete` 或 `Backspace` | 切换焦点窗口 / 软删除选中窗口 |
| 退出跟随 / 弹窗 | `Esc`（终端内 `Shift+Esc` 释放焦点） | 脱离 `Follow` 模式或关闭面板 |
| 紧急熔断本机 Shell | `Ctrl+Shift+K` · `⌘Shift+K` | 立即强杀本机托管的全部共享终端 |

> 经典 TUI（`tcanvas-cli`）的完整 Vim 模态按键与命令表请见 [MANUAL.md](./MANUAL.md)。

---

## 本地质量检查与测试

```bash
# Rust 格式化、严格 Clippy（零警告、禁 unwrap/expect）与全部测试
cd project
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings -W clippy::unwrap_used
cargo test --workspace

# 在 project/ 下继续检查前端。直接运行 TypeScript 测试需 Node 22.18+
cd frontend
node --test src/lib/workspace.test.mjs
pnpm exec tsc --noEmit
pnpm run build
```
