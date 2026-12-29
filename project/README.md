# <img src="frontend/public/tcanvas.svg" width="32" height="32" alt=""> TCanvas

和队友在同一张无限画布上写代码、跑命令、标注图片。 [English](README.en.md)

![三人在 TCanvas 评审翠鸟去噪实验。共享终端、双边滤波结果、Python 源码和 Markdown 记录并排显示。](docs/assets/workspace.png)

TCanvas 用 Rust 编写。打开本机的浏览器就能用，同一局域网里的队友可以直接加入。无需注册账号，也无需部署中心服务器。

- **一起调试。** 打开本地文件，点行号标出代码，再留下评论。把共享终端拖到旁边，队友也能输入命令。
- **各看各的，随时会合。** 每个人都能独立缩放和滚动。点队友头像跟随视角，用图钉或画笔指出细节。
- **下次接着做。** 每个节点都能保存一份画布，连同笔记、批注和终端最后一屏。其他节点离开后，仍可继续编辑。

## 快速开始

安装 Rust stable、Node.js 24 和 pnpm 10。把引号里的文字换成这个房间专用的随机口令。

```sh
git clone https://github.com/Heng-gi/tcanvas-rs.git
cd tcanvas-rs
pnpm --dir frontend install --frozen-lockfile
pnpm --dir frontend build
cargo run --locked -p tcanvas-cli -- --bind 127.0.0.1 --room "替换为私有随机口令"
```

打开[本机画布](http://127.0.0.1:9528/)，输入昵称。点「邀请」→「客户端」，私下把口令发给队友。对方在同一局域网用相同口令启动自己的节点即可，双方都可以保留 `--bind 127.0.0.1`。

关闭网页后服务仍会运行。在启动服务的终端按 `Ctrl+C` 保存房间并退出。

> [!WARNING]
> 只在可信网络中与可信成员使用。HTTP 和 P2P 流量均未加密。上面的 `--bind` 只限制网页访问，局域网节点仍能连接。省略它时，网页默认监听 `0.0.0.0:9528`，任何能打开网页的人都能直接操作宿主机的文件和终端。[安全说明](SECURITY.md)

只用终端时，准备好 Rust 工具链即可。在仓库根目录运行以下命令，输入 `:q` 保存退出。

```sh
cargo run --locked -p tcanvas-cli -- --tui --room "替换为私有随机口令" --file ./tui.tcanvas
```

[安装命令行工具](docs/guide.md#安装命令行工具) · [用一台电脑试双节点协作](docs/guide.md#一台电脑演练双节点协作) · [邀请浏览器访客](docs/guide.md#队友从浏览器加入)

## 为什么做 TCanvas

**去掉了噪点，翠鸟眼睛上方的羽毛还清楚吗？** 终端里只有分数，聊天记录里有两张图，决定滤波效果的几行代码又在编辑器里。等队友加入，往往还得解释哪张图对应哪次运行。

在 TCanvas 里，可以把两次输出摆在代码两侧。Lin 在两张图上标出同一簇羽毛，Noa 标出决定像素权重的两行代码。大家一眼就能看出讨论的是哪一处。

![左侧是高斯滤波结果，右侧是双边滤波结果。两张图的图钉指向同一簇羽毛，手绘箭头连接中间高亮的空间权重和颜色权重。](docs/assets/flow.png)

同一张含噪图，左侧的高斯滤波只按距离加权，右侧的双边滤波还考虑颜色差异。这次实验中，右图的羽毛纹理更清楚，峰值信噪比（PSNR）从 **24.39 dB** 提高到 **27.16 dB**。[在画布上复现这次实验 →](examples/denoise/)

## 协作工具对比

| 协作方式 | [sshx](https://sshx.io/) | [VS Code Live Share](https://learn.microsoft.com/en-us/visualstudio/liveshare/quickstart/browser-join) | [Excalidraw.com](https://github.com/excalidraw/excalidraw#excalidrawcom) | **TCanvas** |
| --- | --- | --- | --- | --- |
| 共享终端 | 可交互 | [只读或可写](https://learn.microsoft.com/en-us/visualstudio/liveshare/use/share-server-visual-studio-code#share-a-terminal) | — | 可交互 |
| 源码协作 | 终端编辑器 | 主机上的项目 | — | 挂载文件、代码草稿 |
| 画布评审 | 排列多个终端 | 跟随编辑位置 | 自由绘图、图片标注 | 行评论、图钉、手绘 |
| 连接方式 | [托管服务](https://github.com/ekzhang/sshx#deployment)，端到端加密 | [直连或中继](https://learn.microsoft.com/en-us/visualstudio/liveshare/reference/connectivity#connection-modes)，云端认证 | [白板协作服务](https://github.com/excalidraw/excalidraw-room) | [局域网节点直连](docs/architecture.md) |
| 无公网时 | 需连接 sshx 服务 | 需连接认证服务 | 可离线绘图 | 可多人实时协作 |
| 浏览器加入 | 邀请链接 | VS Code 网页版 | 房间链接 | 节点提供的网页 |

临时分享远程终端，发一条 sshx 链接就够了。想在同一个项目里打断点、看变量，可以用 [Live Share 联合调试](https://learn.microsoft.com/en-us/visualstudio/liveshare/use/codebug-visual-studio-code)。讨论还停留在草图阶段时，可以直接打开 Excalidraw。

TCanvas 适合在局域网里一起改代码、跑实验、对照结果。**每个节点都能保留房间，终端进程只在启动它的机器上运行。** 该节点退出后，其他节点能看到终端最后一屏，连到它的浏览器访客会断开。要把修改写回挂载的源文件，按 `Ctrl+S` 或 `⌘S`。[了解保存与恢复](docs/guide.md#备份和恢复)

## 文档与贡献

[用户手册](docs/guide.md) · [架构与同步](docs/architecture.md) · [贡献指南](CONTRIBUTING.md) · [报告安全问题](SECURITY.md#私下报告问题)

采用 [MIT 许可证](LICENSE)。感谢 henggi、lord-of-vaegirs 和 ycl-berserk 对早期版本的贡献。
