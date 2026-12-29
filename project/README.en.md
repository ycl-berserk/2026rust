# <img src="frontend/public/tcanvas.svg" width="32" height="32" alt=""> TCanvas

Share terminals, edit code and annotate images on one infinite canvas. Connect over a LAN without an account. [Website](https://heng-gi.github.io/tcanvas-rs/) · [简体中文](README.md)

![A shared shell, a denoised kingfisher image, Python code and Markdown notes in TCanvas](docs/assets/workspace-en.png)

## Quick start

Install stable Rust, Node.js 24 and pnpm 10. Replace the placeholder with a private random token.

```sh
git clone https://github.com/Heng-gi/tcanvas-rs.git
cd tcanvas-rs
pnpm --dir frontend install --frozen-lockfile
pnpm --dir frontend build
cargo run --locked -p tcanvas-cli -- --bind 127.0.0.1 --room "replace-with-a-private-random-token"
```

Open [127.0.0.1:9528](http://127.0.0.1:9528/). Teammates on the same LAN can join by starting TCanvas with the same token.

> [Use only with trusted peers on a trusted network](SECURITY.md). Traffic is unencrypted. Keep `--bind 127.0.0.1`. Anyone who can reach the web interface can use your files and terminals.

![Gaussian and bilateral filter outputs on either side of the code, with pins on the same patch of feathers.](docs/assets/flow-en.png)

[Run the kingfisher denoising example →](examples/denoise/#run-it-in-tcanvas)

## Comparison

| Built-in features | [sshx](https://sshx.io/) | [VS Code Live Share](https://learn.microsoft.com/en-us/visualstudio/liveshare/quickstart/browser-join) | [Excalidraw.com](https://github.com/excalidraw/excalidraw#excalidrawcom) | **TCanvas** |
| :--- | :---: | :---: | :---: | :---: |
| Interactive terminal | ✓ | ✓ | × | ✓ |
| Shared code editor | × | ✓ | × | ✓ |
| Freehand drawing | × | × | ✓ | ✓ |
| Offline LAN collaboration | × | × | × | ✓ |
| P2P without a central service | × | × | × | ✓ |
| Join from a browser | ✓ | ✓ | ✓ | ✓ |

[Guide](docs/guide.md) · [Terminal mode](docs/guide.md#终端界面) · [Architecture](docs/architecture.md) · [Contributing](CONTRIBUTING.md) · [MIT](LICENSE)
