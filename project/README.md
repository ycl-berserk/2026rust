<p align="center">
  <img src="frontend/public/tcanvas.svg" width="72" alt="">
</p>

<h1 align="center">TCanvas</h1>

<p align="center"><strong>在同一张无限画布上读代码、跑命令、做批注。</strong></p>

<p align="center">
  简体中文 · <a href="README.en.md">English</a> &nbsp;·&nbsp;
  <a href="#快速开始">快速开始</a> &nbsp;·&nbsp;
  <a href="docs/guide.md">用户手册</a> &nbsp;·&nbsp;
  <a href="docs/architecture.md">架构</a> &nbsp;·&nbsp;
  <a href="CONTRIBUTING.md">参与开发</a>
</p>

TCanvas 是一个用 Rust 构建的本地优先协作工作区。把出错的代码、终端输出和排查笔记并排放好，点行号标出要讨论的地方，再让队友跟随你的视角。房间保存在本机，局域网内的节点可以直接同步，无需注册账号或部署中心服务器。

![两个本机节点在 TCanvas 里评审一段 Rust 代码。Lin 的光标停在第 9 行，右侧是 Markdown 验收清单和终端历史快照。](docs/assets/workspace.png)

*示例房间里，Lin 正在核对第 9 行的坐标换算。右下角保留了上次测试的输出，重新打开画布也能接着讨论。*

## 快速开始

> [!WARNING]
> **只在可信网络中与可信成员使用。** Web 默认监听 `0.0.0.0:9528`，能访问网页的人无需另输口令即可操作宿主机文件和终端。下方命令把网页限制在本机，局域网 P2P 仍然运行。请先阅读[安全说明](SECURITY.md)。

### 在浏览器中打开画布

准备好 Rust stable、Node.js 24 和 pnpm 10。在仓库根目录执行以下命令，先把引号里的示例文字换成这个房间专用的随机口令。

```sh
pnpm --dir frontend install --frozen-lockfile
pnpm --dir frontend build
cargo run --locked -p tcanvas-cli -- --room "替换为私有随机口令" --bind 127.0.0.1
```

看到 `web=` 后打开 [http://127.0.0.1:9528](http://127.0.0.1:9528/)，输入昵称。以后前端没变时，只需再运行最后一条命令。

1. **标出一行代码。** 点底栏「代码」新建草稿，点行号，再点标题栏的评论气泡写下问题。
2. **把结论放在旁边。** 新建「文档」，拖动标题栏排好位置。按 `0` 让所有窗口回到视野内。
3. **带队友一起看。** 点「邀请」→「客户端」，私下分享口令。队友用相同口令启动自己的节点后，点对方头像即可跟随视角。也可以[在一台电脑上演练双节点协作](docs/guide.md#一台电脑演练双节点协作)。

在空白处按 `Ctrl+K`（macOS 用 `⌘K`）可打开命令面板。关闭标签页后服务和终端会继续运行。在启动服务的终端按 `Ctrl+C` 可保存房间并退出。

### 只用终端

有 Rust 工具链和交互式终端即可运行全屏 TUI。它能与 Web 节点共享文本、绘图和终端。代码编辑器、图片标注和评论请在 Web 中使用。

```sh
cargo run --locked -p tcanvas-cli -- --tui --room "替换为私有随机口令" --name Lin --file ./tui.tcanvas
```

按 `:` 后输入 `new text notes` 并回车，按 `i` 编辑，`Esc` 返回命令模式，`:q` 保存退出。**TUI 的 `Ctrl+K` 会停止本节点的全部终端。** 同机运行多个节点时，每个进程都要使用独立的存档文件。

## 如何协作

| 场景 | 连接方式 | 文件与终端 |
| --- | --- | --- |
| 每人都有开发环境 | 同一局域网中使用相同 `--room`，各自保留 `--bind 127.0.0.1`。自动发现失败时用 `--connect` 连接对方启动输出中的 `p2p=` 地址 | 各自拥有工作区。已共享的终端允许成员输入命令 |
| 队友只有浏览器 | 房主确认网络可信后才开放 `--bind 0.0.0.0`，通过「邀请」→「浏览器」分享 `lan=` 链接 | 访客直接使用房主的工作区和终端，拥有操作权限 |
| 想各自阅读同一份文档 | 默认各自滚动。点窗口的「同步」共享滚动位置，或点头像跟随队友的整个视野 | 正文和窗口位置持续同步，与滚动选项无关 |

**房间存档和源文件分开保存。** 默认的 `room_*.tcanvas` 保存画布、评论和终端最后一屏。要把修改写回挂载的源文件，使用 `Ctrl+S` 或 `⌘S` 并检查窗口状态。并发编辑产生的冲突副本需要手动合并。[查看保存与恢复说明](docs/guide.md#备份和恢复)。

## 常用入口

| 我想…… | 从这里开始 |
| --- | --- |
| 了解快捷键、挂载文件、处理断线或 WSL 连接问题 | [用户手册](docs/guide.md) · [常见问题](docs/guide.md#常见问题) |
| 安装 `tcanvas` 命令，或移动 Web 静态资源 | [本地安装](docs/guide.md#安装命令行工具) |
| 理解一次编辑如何从浏览器同步到另一台机器 | [架构与同步机制](docs/architecture.md) |
| 修改 Rust 或 React 代码并运行测试 | [贡献指南](CONTRIBUTING.md) · [CI 配置](.github/workflows/ci.yml) |
| 确认共享权限或私下报告问题 | [安全说明](SECURITY.md) |

## 许可与致谢

TCanvas 采用 [MIT 许可证](LICENSE)。感谢 henggi、lord-of-vaegirs 和 ycl-berserk 对早期版本的贡献。
