# <img src="frontend/public/tcanvas.svg" width="32" height="32" alt=""> TCanvas

在一张无限画布上共享终端、编辑代码、标注图片。局域网直连，无需账号。 [官网](https://heng-gi.github.io/tcanvas-rs/) · [English](README.en.md)

![TCanvas 中的共享终端、翠鸟去噪结果、Python 代码和 Markdown 笔记](docs/assets/workspace.png)

## 快速开始

需要 Rust stable、Node.js 24 和 pnpm 10。请将示例口令换成随机字符串。

```sh
git clone https://github.com/Heng-gi/tcanvas-rs.git
cd tcanvas-rs
pnpm --dir frontend install --frozen-lockfile
pnpm --dir frontend build
cargo run --locked -p tcanvas-cli -- --bind 127.0.0.1 --room "替换为私有随机口令"
```

打开 [127.0.0.1:9528](http://127.0.0.1:9528/)。同一局域网的队友用相同口令启动即可加入。

> [仅限可信网络和成员](SECURITY.md)。连接未加密。请保留 `--bind 127.0.0.1`，能访问网页的人可直接操作本机文件和终端。

![高斯滤波与双边滤波的结果并排放在代码两侧，图钉指向同一簇羽毛。](docs/assets/flow.png)

[复现图中的翠鸟去噪实验 →](examples/denoise/)

## 工具对比

| 内置能力 | [sshx](https://sshx.io/) | [VS Code Live Share](https://learn.microsoft.com/en-us/visualstudio/liveshare/quickstart/browser-join) | [Excalidraw.com](https://github.com/excalidraw/excalidraw#excalidrawcom) | **TCanvas** |
| :--- | :---: | :---: | :---: | :---: |
| 共享交互式终端 | ✓ | ✓ | × | ✓ |
| 协同代码编辑器 | × | ✓ | × | ✓ |
| 画布自由绘制 | × | × | ✓ | ✓ |
| 无公网多人协作 | × | × | × | ✓ |
| 无中心服务的 P2P | × | × | × | ✓ |
| 浏览器加入 | ✓ | ✓ | ✓ | ✓ |

[用户手册](docs/guide.md) · [终端模式](docs/guide.md#终端界面) · [架构](docs/architecture.md) · [贡献指南](CONTRIBUTING.md) · [MIT](LICENSE)
