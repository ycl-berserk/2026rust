# 架构与同步机制

[项目首页](../README.md) · [使用手册](guide.md) · [贡献指南](../CONTRIBUTING.md) · [安全说明](../SECURITY.md)

每个运行中的 TCanvas 进程都是一个节点。打开两个指向同一服务的浏览器标签页，它们共用一份房间状态和宿主机资源。分别启动 Web 和 TUI 则会得到两个节点，各自维护状态、终端会话和存档，通过局域网同步。即使在同一台机器上，也应给不同进程指定不同的存档路径。

```mermaid
flowchart LR
    Browser["浏览器 · React"] -->|HTTP 请求| Web["Web 节点 · WorkspaceBackend"]
    Web -->|SSE 事件| Browser
    Web <-->|TCP| TUI["TUI 节点 · App"]
    Web <-->|读写| FileA["节点 A 的 .tcanvas"]
    TUI <-->|读写| FileB["节点 B 的 .tcanvas"]
    Web <--> PTYA["节点 A 的 PTY"]
    TUI <--> PTYB["节点 B 的 PTY"]
```

每个节点都能与多个对端建立连接，浏览器只连接所选的 Web 服务。

## 从哪里读代码

| 入口 | 负责的工作 |
| --- | --- |
| [tcanvas-cli](../crates/tcanvas-cli/src/main.rs) | `tcanvas` 默认调用 Web 服务。传入 `--tui` 后，进入 [ratatui 事件循环](../crates/tcanvas-cli/src/app.rs)，处理键鼠、网络事件和终端输出。 |
| [frontend](../frontend/src/App.tsx) | 渲染画布与窗口，管理本地草稿、视口和输入焦点。[bridge.ts](../frontend/src/lib/bridge.ts) 定义 HTTP 请求与事件类型。 |
| [tcanvas-desktop](../crates/tcanvas-desktop/src/lib.rs) | 运行静态文件与 [HTTP/SSE 服务](../crates/tcanvas-desktop/src/http_bridge.rs)。[WorkspaceBackend](../crates/tcanvas-desktop/src/backend.rs) 协调房间、文件、访客和终端。 |
| [tcanvas-core](../crates/tcanvas-core/src/lib.rs) | 定义房间状态、同步操作、合并规则和存档格式。可独立测试，无需启动网络或界面。 |
| [tcanvas-net](../crates/tcanvas-net/src/session.rs) | `PeerManager` 管理节点发现、握手、快照交换、有序消息与断线通知。 |
| [tcanvas-pty](../crates/tcanvas-pty/src/terminal.rs) | 用 `portable-pty` 运行 Shell，保存最近的原始输出，用 `vt100` 解析屏幕。 |

## 跟踪一次文档编辑

以两位用户编辑同一份 Markdown 为例。甲的浏览器连接节点 A，乙的浏览器连接节点 B。

1. **打开画布。** 浏览器请求 `GET /api/state?subscribe=1`。节点持有房间读锁时同时读取画布并预留事件订阅，返回快照和一次性票据。浏览器用票据连接 `/api/events`，补收两次请求之间的变更。票据过期（15 秒）、重复使用或预留队列溢出时，服务重新发送画布快照。已连接的慢客户端落后过多时，事件流会断开并触发重连。
2. **甲修改正文。** [roomQueue.ts](../frontend/src/lib/roomQueue.ts) 按窗口串行提交。对已有文档，[textDiff.ts](../frontend/src/lib/textDiff.ts) 找到公共前后缀，将中间变动表示为一次替换。范围 `[from, to)` 以 UTF-16 码元计数，边界不能切开代理对。例如把 `A🌱B` 改成 `A树B` 时，替换的是 `[1, 3)`。
3. **节点 A 确认。** [patch_widget](../crates/tcanvas-desktop/src/backend/patch.rs) 在写锁内校验基础版本 `(updated_ts, updated_by)`，应用修改，返回新版本。已提交的变更经 SSE 通知本节点的浏览器，并以 `SyncOp` 发给已连接的对端。HTTP 响应和 SSE 到达顺序可能不同，浏览器按有序事件更新补丁所依赖的正文。
4. **乙看到变化。** 节点 B 先还原网络消息，再执行[合并](../crates/tcanvas-core/src/crdt.rs)。[changes.rs](../crates/tcanvas-desktop/src/backend/changes.rs) 比较合并前后的状态，只向乙推送实际改变的内容。即便对端重连发送整份快照，本地页面也能只更新受影响的窗口或像素。

### 两人同时编辑会怎样

| 场景 | 处理方式 |
| --- | --- |
| 两个浏览器向同一节点提交，后到的编辑仍基于旧版本 | 节点拒绝过期补丁。浏览器把未确认的文本另存为标题带 `(recovered)` 的独立窗口。 |
| 两个节点各自接受了不同的并发正文 | 节点根据各自已见过的版本判断并发，用 `(Lamport 时间戳, 节点 ID)` 排序。一个版本保留在原窗口，另一个生成 `Conflict copy · …`。各节点为同一冲突推导出相同的副本 ID。 |
| 甲修改正文，乙移动窗口 | 布局、正文、终端画面分别记录版本，移动和编辑可以同时保留。 |
| 甲删除窗口，乙稍后发来旧快照 | 已删除窗口的 UUID 留有删除记录，可阻止延迟编辑或快照重建窗口。 |

正文冲突需要人工核对。两种副本都会解除原文件路径绑定。评论按 ID 合并，解决状态单独记录版本。图片图钉按参与者分别合并，因此移动自己的图钉可以保留其他人的标记。

## 绘图和终端如何跨端显示

**绘图。** [DrawingQueue](../frontend/src/lib/drawingQueue.ts) 按提交顺序执行画笔、撤销与清空，避免撤销先于画笔到达。Web 节点在[同一次画布更新](../crates/tcanvas-desktop/src/backend/canvas.rs)中处理矢量笔迹和供 TUI 使用的像素投影。覆盖索引记录每个坐标上的笔迹，擦掉顶层笔迹时可以恢复下层颜色。浏览器按[画布分块](../frontend/src/lib/drawingTiles.ts)重绘受影响区域。断线后应核对尚未确认的笔迹。

**终端。** 宿主节点同时维护实时 ANSI 字节流和可保存的屏幕文本。`xterm.js` 可以重放最近的原始输出（最多 256 KiB），TUI 和历史窗口可以使用屏幕文本。刷新网页后仍能接回存活的进程。宿主断开或从存档重启后，窗口只显示历史画面，收到宿主的有效[会话声明](../crates/tcanvas-desktop/src/backend/shells.rs)后才恢复输入。进程退出会记录为 `exited`。

## 节点连接与版本兼容

[发现服务](../crates/tcanvas-net/src/transport.rs)每两秒向局域网广播地址和本机回环地址发送 UDP 消息，默认目标端口为 `9527`。节点另行监听系统分配的 TCP 端口。手动连接时，`--connect` 使用对方的 **P2P 地址**。Web 的 `--bind` 和 `--port` 仅配置 HTTP/SSE 服务，不会关闭节点发现或限制 P2P 监听。

握手时双方交换节点信息、房间口令摘要和协议版本。摘要匹配用于识别同一房间，连接没有传输加密。浏览器访问与节点握手的权限边界见[安全说明](../SECURITY.md)。

握手成功后，发送方先把房间快照放入队列，再注册后续操作的发送通道。这两步持有同一把房间读锁，避免初始快照与实时更新之间遗漏编辑。

| [协议版本](../crates/tcanvas-net/src/protocol.rs) | 发送策略 |
| --- | --- |
| v1 及更早 | 使用旧版单帧消息，单帧最多 16 MiB，省略新版终端会话和聊天历史消息。 |
| v2 | 支持多帧消息，整条编码后消息最多 128 MiB。支持终端会话和聊天历史。 |
| v3 | 支持基于连接的增量传输和显式离场通知。 |
| v4 | 终端滚屏或多行变动时，若更节省空间，可发送多段行替换。 |

[增量缓存](../crates/tcanvas-net/src/delta.rs)按连接、收发方向分开维护，各方向最多 64 项、32 MiB。缓存跟踪线上实际传输的内容，即使某次操作被本地合并逻辑拒绝，也要推进缓存。缺少基础版本或改动过大时直接发送完整操作。重连从新快照开始。

**离线判断分两层。**  [浏览器在线状态](../crates/tcanvas-desktop/src/backend/presence.rs)按标签页续期，同一身份的最后一个标签页断开时清除光标。静默掉线通常在最后一次响应后 3.5～3.75 秒清理，旧版网页约 35 秒。节点之间使用独立的 TCP 心跳，v3 起空闲时每秒一次，收到首条消息后连续约 4 秒没有收到数据才判定超时。首条消息和旧版节点使用 15 秒超时。

## 存档、草稿与文件写回

| 数据 | 位置与恢复方式 |
| --- | --- |
| 房间状态 | [存档格式](../crates/tcanvas-core/src/storage.rs)为 `tcanvas/2`，默认路径为工作目录下的 `room_<口令的 SHA-256>.tcanvas`。保存时先在目标目录写临时文件，刷盘后重命名。上一份不同的存档保存在 `*.previous.tcanvas`。 |
| Web 附加信息 | [persistence.rs](../crates/tcanvas-desktop/src/backend/persistence.rs) 将聊天和已退出的终端 ID 写入 `*.tcanvas.meta.json`，把最近的房间口令和路径写入 `.tcanvas-recent.json`。 |
| 未确认的编辑 | 浏览器按草稿写入 `localStorage`。较大的文档先保留完整草稿，后续小改动只保存相对它的一份差异。清理浏览器站点数据会丢失这些草稿。 |
| 挂载的工作区文件 | 写回时校验原文，检测到外部更改时拒绝覆盖。支持 Web Crypto 且增量较小时，桥接服务校验修改前后的摘要，应用补丁并保留原有 CRLF 换行风格。其他情况下发送完整正文和预期原文。 |

Web 节点每秒检查一次房间变更，保存失败后保持待保存状态并重试。TUI 在变更停下约 800 毫秒或连续变更约 2 秒后尝试保存。重新加载时，节点从存档中的最大逻辑时间戳恢复时钟。保存房间与写回挂载文件是两次独立操作。检查原文件是否保存成功时，请看对应窗口的状态。

## 回归测试入口

从仓库根目录运行以下命令。完整环境与检查流程见[贡献指南](../CONTRIBUTING.md)。

| 要验证的行为 | 命令 |
| --- | --- |
| 重启、删除记录与并发草稿 | `cargo test --locked -p tcanvas-core --test recovery` |
| 乱序到达的图片图钉 | `cargo test --locked -p tcanvas-core --test pin_sync` |
| 分帧、跨版本通信、断线与收敛 | `cargo test --locked -p tcanvas-net` |
| 画布覆盖、订阅交接、终端状态与文件写回 | `cargo test --locked -p tcanvas-desktop --lib` |
| 浏览器增量更新与离线恢复 | `node --test frontend/src/lib/bridgeDelta.test.mjs frontend/src/lib/workspace.test.mjs` |
