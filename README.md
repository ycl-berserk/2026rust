# <img src="frontend/public/tcanvas.svg" width="32" height="32" alt=""> TCanvas

TCanvas 是用 Rust 编写的局域网协作画布。**Web 和 TUI 可以加入同一个房间**，一起写笔记、画图、操作共享终端。

- [**Web · 浏览器界面**](#web)　编辑代码、标注图片，跟随队友视角。
- [**TUI · 终端界面**](#tui)　在全屏终端写笔记、画图、运行命令，无需构建前端。

[官网](https://ycl-berserk.github.io/2026rust/) · [在线体验](https://ycl-berserk.github.io/2026rust/demo/) · [操作手册](docs/guide.md) · [English](README.en.md)

[![TCanvas Web 界面，终端、图片、代码和笔记在同一张画布上](docs/assets/workspace.png)](https://ycl-berserk.github.io/2026rust/demo/)

## 快速开始

安装 Git 和 Rust stable，下载源码。下面两种界面任选一种，把 `--room` 后的文字换成自己的随机口令。

```sh
git clone --branch feat/tcanvas-rs --single-branch https://github.com/ycl-berserk/2026rust.git tcanvas-rs
cd tcanvas-rs
```

### Web

Web 是默认界面，另需 Node.js 24 和 pnpm 10。首次运行先构建前端，以后只需执行最后一行。

```sh
pnpm --dir frontend install --frozen-lockfile
pnpm --dir frontend build
cargo run --locked --bin tcanvas -- --web --bind 127.0.0.1 --room "替换为私有随机口令"
```

打开 [127.0.0.1:9528](http://127.0.0.1:9528/)，输入昵称。点底栏「文档」，写下第一条笔记。在启动服务的终端按 `Ctrl+C` 保存并退出。

### TUI

在交互式终端中运行，无需 Node.js 或浏览器。

```sh
cargo run --locked --bin tcanvas -- --tui --room "替换为私有随机口令"
```

输入 `:new text notes` 并回车，按 `i` 写笔记。按 `Esc` 返回命令模式，输入 `:q` 并回车保存退出。

**邀请队友**　同一局域网内，队友用相同口令启动 Web 或 TUI，就能看见你的笔记。[在一台电脑上试用两个界面](docs/guide.md#一台电脑演练双节点协作)

> 仅与可信成员在可信网络中使用。连接未加密，成员可操作共享终端。Web 请保留 `--bind 127.0.0.1`。[安全说明](SECURITY.md)

## 工具对比

| 内置能力 | [sshx](https://sshx.io/) | [VS Code Live Share](https://learn.microsoft.com/en-us/visualstudio/liveshare/quickstart/browser-join) | [Excalidraw.com](https://github.com/excalidraw/excalidraw#excalidrawcom) | **TCanvas** |
| :--- | :---: | :---: | :---: | :---: |
| 共享交互式终端 | ✓ | ✓ | × | ✓ |
| 协同代码编辑器 | × | ✓ | × | ✓ |
| 画布自由绘制 | × | × | ✓ | ✓ |
| 无公网多人协作 | × | × | × | ✓ |
| 无中心服务的 P2P | × | × | × | ✓ |
| 浏览器加入 | ✓ | ✓ | ✓ | ✓ |

[示例源码](examples/denoise/) · [架构](docs/architecture.md) · [贡献指南](CONTRIBUTING.md) · [MIT](LICENSE)
