# TCanvas 用户使用手册（Manual）

本手册面向初次使用与进阶协作的用户，系统介绍 **TCanvas** 的两套入口（**无限画布 Web / 桌面工作空间 `tcanvas-desktop`** 与 **经典全屏终端 TUI `tcanvas-cli`**）、局域网多设备组队方式、四大协作组件操作、评论/聊天、`Sync` 与 `Follow` 协同机制、右上角设置项详解、安全门禁与常见问题排查。

---

## 1. 启动方式与跨设备入房指南

TCanvas 完全去中心化、无需云账号，房间内所有成员通过共享 `--room <TOKEN>` 的 SHA-256 哈希互相鉴权。

### 1.1 启动无限画布工作空间（`tcanvas-desktop`，推荐）

首次使用先构建前端静态资源（后续如未修改前端代码无需重复构建）：

```bash
cd project/frontend
pnpm install
pnpm run build
```

然后启动 Rust 后端服务：

```bash
cd project
cargo run -p tcanvas-desktop -- --room <TOKEN> --name <USER_NAME> [可选参数]
```

启动后终端会打印本机监听信息（含局域网网页地址与 P2P TCP 端口），默认打开浏览器访问 `http://127.0.0.1:9528/` 即可进入无限画布。

#### `tcanvas-desktop` 命令行参数

| 参数 | 默认值 | 说明 |
| --- | --- | --- |
| `--room <TOKEN>` | `rust-p2p` | 房间口令。仅广播和校验 SHA-256 哈希，不传输明文。 |
| `--name <USER_NAME>` | `Alice` | 你的协同昵称，会显示在队友光标、评论、聊天与终端标题中。 |
| `--bind <IP>` | `0.0.0.0` | HTTP/SSE 桥接与静态网页监听地址；`0.0.0.0` 允许同局域网其他设备浏览器访问。 |
| `--bridge-port <PORT>` | `9528` | Web/SSE 端口。本机同时启动多个独立节点时可设为 `9529` 等不同端口。 |
| `--udp-port <PORT>` | `9527` | 局域网 UDP 广播发现端口，同一房间成员需保持一致。 |
| `--cwd <DIR>` | 当前目录 | 本地 PTY 终端初始工作目录，以及本地文件挂载/保存的根目录。 |
| `--file <PATH>` | `./room_<token前8位>.tcanvas` | 本地房间状态持久化文件路径。 |
| `--connect <IP:PORT>` | 无 | 可选的直连对端 P2P TCP 地址，用于跨子网或路由器屏蔽 UDP 广播时手动互联。 |

### 1.2 别人如何加入你的房间？（兼容 Windows / WSL / Linux / macOS / 华为鸿蒙）

根据队友的协作需求，有两种加入方式：

1. **零安装浏览器直连（适合轻量查看、评论、编辑与共用宿主机终端）**：
   - 点开右上角齿轮图标，复制 **Cross-Device Browser Join** 栏里的 `http://<房主局域网IP>:9528`；
   - 队友用 Windows / macOS / Linux 电脑或华为平板、手机的浏览器直接打开即可入房（支持平板双指捏合缩放和触摸拖拽）。
   - *注：若房主在 Windows 的 WSL2 内启动，WSL2 默认分配虚拟子网 `172.x.x.x`，需要物理局域网其他设备访问时建议在原生 Windows 启动或在 `.wslconfig` 中开启 `networkingMode=mirrored`。*
2. **独立 P2P 双节点互联（推荐，双方各自拥有本机文件系统与独立终端）**：
   - 队友在自己设备上启动 `tcanvas-desktop --room <相同TOKEN> --name <队友昵称>`；
   - 同局域网下每 2 秒自动通过 UDP `9527` 发现并建立 TCP 握手（本机双开也会通过回环地址自动发现）；
   - 如因校园网/路由器隔离未能自动发现，在右上角齿轮菜单的 **Connect LAN Peer (`IP:PORT`)** 输入对方显示的地址并点击 **`Dial`** 即可直连。

---

## 2. 无限画布交互与界面布局

- **左上角胶囊 HUD**：显示房间号 `#<TOKEN>`、在线节点数（如 `2 LAN · :<TCP端口>`）以及一键复制入房命令按钮。
- **右上角胶囊 HUD**：显示在线成员彩色头像、`Follow` 视角跟随按钮、房间聊天开关（带未读红点）以及设置齿轮。
- **底部悬浮工具坞（Dock）**：快捷新建 `+ Terminal`、`+ Markdown`、`+ Code`、`+ Image`、`Mount`（挂载工作区本地文件）、选择/抓手工具切换、缩放百分比显示与重置、`Ctrl K` / `⌘K` 命令面板入口。
- **屏外协作者边缘指针**：当队友位于当前视野之外时，画布边缘会出现带方向箭头的彩色姓名徽章，点击即可平滑飞跃至队友所在位置（取代遮挡视野的常驻小地图）。
- **丝滑缩放与防冲突**：所有画布缩放（`Ctrl+滚轮`、触控板双指捏合、平板双指捏合、`Ctrl + / - / 0`）均在浏览器捕获阶段接管，**绝不会触发浏览器整页缩放导致顶栏/底栏错位或消失**；鼠标位于可滚动组件（终端、Markdown、代码）内部时，普通滚轮自然滚动组件内容。

---

## 3. 四大协作组件使用指南

### 3.1 交互式终端（Terminal / PTY）

- **本地一致体验**：底层由 `portable-pty` 驱动真实操作系统 Shell（Windows 自动选用 `pwsh`/`powershell`/`cmd`，Linux/macOS 自动选用 `$SHELL`/`zsh`/`bash`/`sh`），前端采用原生 `@xterm/xterm` 渲染，支持 `vim`、`less`、`git diff`、`Tab` 补全、`Ctrl+C`、`Ctrl+R` 等。
- **跨端完整 ANSI 彩色同步**：宿主机终端的原始 ANSI 字节流实时广播给房间所有节点，其他成员看到与宿主机一致的彩色语法与目录高亮（并内置 WSL NTFS `dircolors` 刺眼绿底自动柔化优化，保证目录名清晰可读）。
- **持久化终端自动重连与复活**：后端重启加载 `.tcanvas` 时会自动重新拉起本机名下的历史终端；若画布上存在已离线宿主的遗留终端，任意成员首次点击输入时会自动唤醒可用 PTY，杜绝“无法输入的死终端”。
- **退出终端焦点**：按 `Shift+Esc` 可将键盘焦点从终端释放回画布。

### 3.2 Markdown 文档

- **双模式一键切换**：
  - **`Render`（渲染直编模式）**：默认模式，基于 TipTap 实现所见即所得（WYSIWYG），直接在渲染后的标题、列表、表格、引用块、代码块上点击修改并实时同步。
  - **`Source`（源码模式）**：基于 CodeMirror 6，支持标准 Markdown 源码编辑、**`Ctrl+F` 表格中英文宽度自动对齐**以及本地磁盘差异（Diff）预览。
- **本地挂载与原子保存**：通过底部 `Mount` 或拖入本地 `.md` 文件打开，修改后点击标题栏 **`Save Local`**（或按 `Ctrl+S` / `⌘S`）将内容原子写回本机源文件（先写临时文件再 `rename`，防止写入中断损坏原文件）。

### 3.3 代码文件（Code）

- 支持直接编辑并实时同步（Rust / TypeScript / JavaScript / Python / JSON 等语法高亮）。
- **行号锚点定位**：点击左侧行号槽可高亮标记讨论行区间，新建评审评论时会自动带上行号锚点（如 `L42–L48`）。
- 同样支持通过 `Mount` 挂载工作区代码文件并原子保存回本地磁盘。

### 3.4 图片（Image）

- 支持直接拖拽本地图片到画布，或在画布上按 `Ctrl+V` / `⌘V` 粘贴剪贴板截图。
- 点击图片任意位置可放置协作图钉（Pins）标注讨论点，并支持点击标题栏 `Save` 下载保存到本地。

---

## 4. 评审评论、房间聊天、`Sync` 与 `Follow`

### 4.1 非破坏性评审评论（Review Comments）
点击任意组件（Terminal / Markdown / Code / Image）标题栏的**评论气泡按钮**即可展开右侧只读评论抽屉：
- 仅记录批注与上下文锚点，**绝不修改组件原始内容**；
- 支持多人回复与标记已解决（Resolve / Reopen），通过 CRDT 集合并集无冲突同步。

### 4.2 局域网 P2P 房间聊天（Room Chat）
点击右上角聊天图标展开实时聊天面板，所有消息直接经局域网 P2P 广播，折叠时自动显示未读消息数角标。

### 4.3 `Sync`（同步滚动）与 `Follow`（视角跟随）的区别

| 功能 | 入口位置 | 行为说明 |
| --- | --- | --- |
| **内容协同（常开）** | 底层 CRDT + PTY 流 | 无论是否开启 `Sync` / `Follow`，文本、代码、终端输入输出、图片、窗口位置与评论**始终实时同步**。 |
| **`Sync`（同步滚动）** | 单个窗口标题栏 | **仅同步该窗口内的滚动条位置**。默认关闭（多人可各自看同一文件的不同行）；开启 `Sync ON` 后，任意成员在该窗口内滚动时，所有人对齐到同一阅读位置，且具备本地滑动优先保护，无来回晃动。 |
| **`Follow`（视角跟随）** | 右上角 HUD / 点击队友头像 | 你的整个无限画布**缩放、平移镜头**以及当前活跃窗口的滚动位置都会自动跟随目标队友；手动拖拽/缩放画布或按 `Esc` 立即脱离跟随。 |

---

## 5. 右上角设置菜单（P2P Workspace Control）详解

点击右上角齿轮图标可打开工作空间控制面板，从上到下依次为：

1. **后端状态角标（`Rust P2P Live` / `Tauri Native` / `Offline`）**：指示当前前端是否已连接本地 Rust 后端。
2. **Cross-Device Browser Join**：展示供局域网其他设备零安装打开的网页地址与当前客户端系统标识，点击 `Copy` 一键复制。
3. **Connect LAN Peer (`IP:PORT`) + `Dial`**：右上角显示本机 P2P TCP 地址；输入队友的 `IP:PORT` 点 `Dial` 可绕过 UDP 广播直接建立 TCP 协同连接。
4. **Content font size（`A-` / `15px` / `A+`）**：实时调整终端、Markdown 与代码窗口的字号（`12px ~ 24px`），点击中间数值重置为 `15px`。
5. **Auto-save to local disk**：勾选后，修改已挂载的本地 Markdown/代码文件会在防抖后自动原子写回本地磁盘；取消勾选则仅在点击 `Save Local` 或按 `Ctrl+S`/`⌘S` 时手动落盘。
6. **Request `@host` Shared Shell**：向房间内另一台宿主机申请开启共享终端（对应 TUI `:new shell @host`），对方必须点击安全横幅上的 **Allow** 才会拉起终端。
7. **Kill All Local Shared Shells**：紧急安全熔断按钮（快捷键 `Ctrl+Shift+K` / `⌘Shift+K`），一键强杀本机所有共享终端进程并从画布移除。

---

## 6. 经典全屏终端 TUI（`tcanvas-cli`）使用指南

如果你更偏好纯终端无浏览器环境，可以安装并运行 `tcanvas-cli`：

```bash
cd project
cargo install --path crates/tcanvas-cli --locked
tcanvas --room <TOKEN> --name <USER_NAME> [--file <PATH>] [--udp-port 9527] [--connect <IP:PORT>]
```

### 6.1 Vim 模态状态机
- **`-- COMMAND --`（蓝）**：默认模式，`WASD`/方向键平移视口、`:` 输入底栏命令、`c` 进入涂鸦、`Tab` 轮换选中、`Enter`/`i` 进入组件编辑、`Delete`/`Backspace` 删除组件、鼠标拖拽标题栏移动、拖拽右下角 `◢` 缩放。
- **`-- CANVAS --`（洋红）**：半块字符 `'▀'` 双倍垂直分辨率像素白板，左键绘制、右键擦除、`1`–`8` 切换颜色、`[`/`]` 调节笔刷（`1×1` ~ `3×3`）。
- **`-- TEXT --`（绿）**：浮动 Markdown/代码编辑，支持 Rust/Python/Bash/C 围栏高亮与 `Ctrl+F` 表格自动对齐。
- **`-- SHELL --`（黄）**：嵌入式 PTY 交互终端；单击 `Esc` 返回命令模式，**250ms 内双击 `Esc`** 向内部终端透传原始 `\x1b`（方便操作 `vim`/`less`）。

### 6.2 TUI 底栏命令速查

| 命令 | 示例 | 功能说明 |
| --- | --- | --- |
| `:new text [标题]` | `:new text 接口设计` | 新建浮动 Markdown / 代码编辑框 |
| `:new shell` | `:new shell` | 启动本机交互式 PTY Shell |
| `:new shell @host` | `:new shell @host` | 向房主请求共享 Shell（需房主按 `Y` 授权，按 `Ctrl+K` 可随时熔断） |
| `:color <颜色>` | `:color #FF6B6B` | 设置画笔颜色（支持预设色名与 `#RRGGBB`） |
| `:brush <1\|2\|3>` | `:brush 2` | 设置画笔像素尺寸 |
| `:bg <dark\|light>` | `:bg dark` | 切换画布背景主题 |
| `:goto <x> <y>` | `:goto 0 0` | 视口跳转到世界坐标 `(x, y)` |
| `:save` / `:quit` | `:save` | 立即原子保存 `.tcanvas` / 保存并退出 |

---

## 7. 本地持久化与常见问题排查（FAQ）

### 持久化与容错
- **异步防抖原子落盘**：桌面端在最后一次非临时性改动后约 **1000ms** 通过 `spawn_blocking` 异步写盘（TUI 为 800ms），写入流程始终为 `*.tcanvas.tmp` → `rename`，确保断电或强退不损坏数据；高频终端输出和鼠标位置不触发磁盘写入，保证流畅度。
- **不提交运行时文件**：`.gitignore` 已默认忽略 `*.tcanvas`、`*.tcanvas.tmp`、`target/`、`frontend/node_modules/` 与 `frontend/dist/`。

### 常见问题（FAQ）

1. **同一局域网两台设备没有自动发现彼此？**
   - 检查双方 `--room` 口令与 `--udp-port` 是否一致；
   - 若校园网/公司 Wi-Fi 屏蔽 UDP 广播，可在右上角设置菜单的 **Connect LAN Peer** 输入对方的 `IP:PORT` 点击 `Dial`（或启动时传入 `--connect <IP:PORT>`）。
2. **在 WSL2 里启动后端，其他电脑打不开网页怎么办？**
   - WSL2 默认 NAT 模式下局域网 IP 为虚拟网段（`172.x.x.x`）。如需物理局域网内的 Mac、Windows 或华为设备访问，可在宿主机原生 Windows 启动 `tcanvas-desktop`，或在 Windows 用户目录 `.wslconfig` 中配置 `networkingMode=mirrored` 并重启 WSL。
3. **本机单设备想测试双人协同怎么开？**
   - 分别在两个终端启动：
     - 终端 1：`cargo run -p tcanvas-desktop -- --room demo --name Alice --bridge-port 9528`
     - 终端 2：`cargo run -p tcanvas-desktop -- --room demo --name Bob --bridge-port 9529 --file /tmp/bob.tcanvas`
   - 浏览器分别打开 `http://127.0.0.1:9528/` 和 `http://127.0.0.1:9529/`，2 秒内即会自动互联。
4. **打开页面时提示等待本地 Rust 后端？**
   - 请确认 `tcanvas-desktop` 已启动；若修改过前端代码，请先在 `project/frontend` 执行 `pnpm run build` 后刷新页面。
