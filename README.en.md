# <img src="frontend/public/tcanvas.svg" width="32" height="32" alt=""> TCanvas

TCanvas is a shared canvas for your LAN, written in Rust. **Web and TUI users can join the same room** to write notes, draw and run commands together.

- [**Web · Browser interface**](#web) — Edit code, annotate images, leave comments and follow a teammate’s view.
- [**TUI · Terminal interface**](#tui) — Write notes, draw and run commands in a full-screen terminal. No frontend build required.

[Website](https://ycl-berserk.github.io/2026rust/) · [Try the Web demo](https://ycl-berserk.github.io/2026rust/demo/) · [User guide (中文)](docs/guide.md) · [简体中文](README.md)

[![The TCanvas Web interface with a shared shell, an image, code and Markdown notes](docs/assets/workspace-en.png)](https://ycl-berserk.github.io/2026rust/demo/)

## Quick start

Install Git and stable Rust, then clone the repository. Pick either interface below and replace the `--room` placeholder with a private random token.

```sh
git clone --branch feat/tcanvas-rs --single-branch https://github.com/ycl-berserk/2026rust.git tcanvas-rs
cd tcanvas-rs
```

### Web

Web is the default interface. It also requires Node.js 24 and pnpm 10. Build the frontend once. On subsequent launches, run just the last line.

```sh
pnpm --dir frontend install --frozen-lockfile
pnpm --dir frontend build
cargo run --locked --bin tcanvas -- --web --bind 127.0.0.1 --room "replace-with-a-private-random-token"
```

Open [127.0.0.1:9528](http://127.0.0.1:9528/), choose a name and click **Markdown** in the bottom toolbar to write your first note. Press `Ctrl+C` in the terminal that started the server to save and quit.

### TUI

Run this in an interactive terminal. You can skip Node.js and the browser.

```sh
cargo run --locked --bin tcanvas -- --tui --room "replace-with-a-private-random-token"
```

Type `:new text notes` and press Enter, then press `i` to write. Press `Esc` to return to command mode, type `:q` and press Enter to save and quit.

**Invite a teammate** — Have them start Web or TUI on the same LAN with the same token. Your note will appear in their room. [Try both interfaces on one machine](docs/guide.md#一台电脑演练双节点协作).

> Use only with trusted people on a trusted network. Traffic is unencrypted and room members can type into shared shells. Keep `--bind 127.0.0.1` for Web. [Security notes](SECURITY.md)

## Comparison

| Built-in features | [sshx](https://sshx.io/) | [VS Code Live Share](https://learn.microsoft.com/en-us/visualstudio/liveshare/quickstart/browser-join) | [Excalidraw.com](https://github.com/excalidraw/excalidraw#excalidrawcom) | **TCanvas** |
| :--- | :---: | :---: | :---: | :---: |
| Interactive terminal | ✓ | ✓ | × | ✓ |
| Shared code editor | × | ✓ | × | ✓ |
| Freehand drawing | × | × | ✓ | ✓ |
| Offline LAN collaboration | × | × | × | ✓ |
| P2P without a central service | × | × | × | ✓ |
| Join from a browser | ✓ | ✓ | ✓ | ✓ |

[Example source](examples/denoise/#run-it-in-tcanvas) · [Architecture](docs/architecture.md) · [Contributing](CONTRIBUTING.md) · [MIT](LICENSE)
