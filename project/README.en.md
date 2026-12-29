# <img src="frontend/public/tcanvas.svg" width="32" height="32" alt=""> TCanvas

Write code, run commands and mark up images together on an infinite canvas. [简体中文](README.md)

![Three people reviewing a denoising experiment in TCanvas. A shared shell, a filtered image of a kingfisher, Python code and Markdown notes sit side by side.](docs/assets/workspace-en.png)

TCanvas is written in Rust. Open it in your browser and invite teammates on the same LAN. You don’t need an account or a central server.

- **Debug together.** Open a local file, pin a line and leave a comment. Drag a shared shell next to the code. Your teammates can run commands too.
- **Explore independently.** Pan, zoom and scroll at your own pace. Click a teammate’s avatar to follow their view. Drop a pin or draw on the canvas to point something out.
- **Pick up where you left off.** Each peer can save the canvas, notes, comments and last screen of each terminal. You can keep working after other peers leave.

## Quick start

Install stable Rust, Node.js 24 and pnpm 10. Replace the quoted placeholder with a private random token for this room.

```sh
git clone https://github.com/Heng-gi/tcanvas-rs.git
cd tcanvas-rs
pnpm --dir frontend install --frozen-lockfile
pnpm --dir frontend build
cargo run --locked -p tcanvas-cli -- --bind 127.0.0.1 --room "replace-with-a-private-random-token"
```

Open [the canvas](http://127.0.0.1:9528/) and choose a name. Go to **Invite → Desktop App** and share the token privately. A teammate on the same LAN can start a node with the same token. Both of you can keep `--bind 127.0.0.1`.

Closing the tab leaves the server running. Press `Ctrl+C` in the terminal that started it to save the room and quit.

> [!WARNING]
> Use TCanvas only with trusted people on a trusted network. HTTP and peer traffic are unencrypted. The `--bind` flag above limits web access to your machine. LAN peers can still connect. Without the flag, the web server listens on `0.0.0.0:9528`. Anyone who can reach it can use the host’s files and shells without a room token. [Security notes](SECURITY.md)

For the terminal interface, all you need is a Rust toolchain. Run this from the repository root. Type `:q` to save and quit.

```sh
cargo run --locked -p tcanvas-cli -- --tui --room "replace-with-a-private-random-token" --file ./tui.tcanvas
```

[Install the CLI](docs/guide.md#安装命令行工具) · [Try two nodes on one machine](docs/guide.md#一台电脑演练双节点协作) · [Invite browser guests](docs/guide.md#队友从浏览器加入)

## Why TCanvas?

**Did the filter remove the noise without blurring the feathers above the kingfisher’s eye?** The scores are in a terminal, the images are in a chat thread and the filter is open in an editor. When a teammate joins, the first question is usually which run produced which image.

In TCanvas, put the code between the two outputs. Lin pins the same patch of feathers in both images. Noa highlights the two lines that determine how much each neighboring pixel contributes.

![The Gaussian result on the left and the bilateral result on the right, with matching pins above the eye. Hand-drawn arrows connect the images to the highlighted distance and color terms in the middle.](docs/assets/flow-en.png)

Both filters saw the same noisy image. The Gaussian filter on the left weights pixels by distance. The bilateral filter on the right also accounts for color differences. On this image, it preserved more feather detail and raised the peak signal-to-noise ratio (PSNR) from **24.39 dB** to **27.16 dB**. [Run the example on your canvas →](examples/denoise/)

## How the tools compare

| Workflow | [sshx](https://sshx.io/) | [VS Code Live Share](https://learn.microsoft.com/en-us/visualstudio/liveshare/quickstart/browser-join) | [Excalidraw.com](https://github.com/excalidraw/excalidraw#excalidrawcom) | **TCanvas** |
| --- | --- | --- | --- | --- |
| Shared shell | Interactive | [Read-only or writable](https://learn.microsoft.com/en-us/visualstudio/liveshare/use/share-server-visual-studio-code#share-a-terminal) | — | Interactive |
| Code editing | Terminal editor | Host project | — | Mounted files and drafts |
| Review | Arrange terminals | Follow an editor | Draw and annotate images | Line comments, pins and ink |
| Connection | [Hosted service](https://github.com/ekzhang/sshx#deployment), end-to-end encrypted | [Direct or relayed](https://learn.microsoft.com/en-us/visualstudio/liveshare/reference/connectivity#connection-modes), cloud authentication | [Collaboration server](https://github.com/excalidraw/excalidraw-room) | [LAN peers](docs/architecture.md) |
| Without internet | Needs sshx service | Needs cloud auth | Offline drawing | Live LAN sessions |
| Browser access | Invite link | VS Code for the Web | Room link | A node’s web server |

Try sshx to share a remote shell, [Live Share to debug a project together](https://learn.microsoft.com/en-us/visualstudio/liveshare/use/codebug-visual-studio-code) or Excalidraw to sketch an idea. TCanvas fits teams that want to edit code, run experiments and compare results together on an offline LAN.

**Peers share the room. Each shell runs on the machine that started it.** If that node leaves, the others can keep its last terminal screen. Browser guests connected to that node lose their connection. Save changes to mounted files separately with `Ctrl+S` or `⌘S`. [Saving and recovery](docs/guide.md#备份和恢复)

## Documentation and contributing

The [user guide](docs/guide.md), [architecture notes](docs/architecture.md), [contributing guide](CONTRIBUTING.md) and [security policy](SECURITY.md) are in Chinese.

[MIT license](LICENSE). Thanks to henggi, lord-of-vaegirs and ycl-berserk for their early contributions.
