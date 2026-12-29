<p align="center">
  <img src="frontend/public/tcanvas.svg" width="72" alt="">
</p>

<h1 align="center">TCanvas</h1>

<p align="center"><strong>Read code, run commands and leave notes on one infinite canvas.</strong></p>

<p align="center">
  <a href="README.md">简体中文</a> · English &nbsp;·&nbsp;
  <a href="#quick-start">Quick start</a> &nbsp;·&nbsp;
  <a href="#working-together">Collaboration</a> &nbsp;·&nbsp;
  <a href="#development">Development</a>
</p>

TCanvas is a local-first workspace built with Rust. Put a failing test next to its source, pin the line you want to discuss and invite a teammate to follow your view. Each node saves its own copy of the room. Peers sync directly over a LAN without an account or a central server.

![Two peers reviewing Rust code in TCanvas. Lin is pointing to line 9. A Markdown checklist and the last terminal screen sit alongside the editor.](docs/assets/workspace.png)

*In this sample room, Lin is checking a coordinate conversion. The terminal snapshot keeps the last test output in view after the session ends.*

## Quick start

> [!WARNING]
> Use TCanvas only with trusted people on a trusted network. By default the web server listens on `0.0.0.0:9528`. Anyone who can reach it can use host files and terminals without entering a room token. The commands below restrict HTTP access to this machine. LAN discovery and peer connections remain active.

### Web canvas

Install stable Rust, Node.js 24 and pnpm 10. Run these commands from the repository root. Replace the quoted placeholder with a private, randomly generated token for your room.

```sh
pnpm --dir frontend install --frozen-lockfile
pnpm --dir frontend build
cargo run --locked -p tcanvas-cli -- --room "replace-with-a-private-random-token" --bind 127.0.0.1
```

Open [http://127.0.0.1:9528](http://127.0.0.1:9528/) and choose a display name. If you haven't changed the frontend, only the last command is needed next time.

1. Create a code window, click a line number to pin it and add a comment from the title bar.
2. Add a Markdown document for notes. Drag the title bars to arrange both windows and press `0` on the canvas to fit them in view.
3. Open the command palette with `Ctrl+K` or `⌘K`. To stop the server and its shells, press `Ctrl+C` in the launching terminal. Closing the browser leaves them running.

To install the launcher, run `cargo install --locked --path crates/tcanvas-cli`. The binary serves the built assets from disk. Keep `frontend/dist` and use `--frontend-dir` with its absolute path if you move the files.

### Terminal interface

The full-screen TUI needs only the Rust toolchain, system build tools and an interactive terminal. It shares text, drawing and terminal sessions with web nodes. Use the web interface for the code editor, image pins and review comments.

```sh
cargo run --locked -p tcanvas-cli -- --tui --room "replace-with-a-private-random-token" --name Lin --file ./tui.tcanvas
```

Enter `:new text notes`, press `i` to edit and `Esc` to return to command mode. Use `:q` to save and exit. **In the TUI, `Ctrl+K` stops all shells hosted by this node.** Give simultaneous processes distinct save files.

## Working together

- **Two peers.** Run a node on each machine with the same `--room` token. Both web servers can stay on `127.0.0.1`. If automatic discovery fails, pass the other node's `p2p=` address to `--connect`. Each node owns its workspace. Room members can type into shared shells.
- **A browser guest.** Only if you trust every device that can reach the host, restart with `--bind 0.0.0.0` and share the printed `lan=` link privately. Guests use the host’s files and terminals. The guest flag identifies a browser participant and grants no isolation.
- **Review at your own pace.** Content and layout sync automatically. Enable **Sync** to share a window's scroll position. Click a participant's avatar to follow their view.

The local `room_*.tcanvas` snapshot contains the canvas, comments and last terminal screen. Save mounted files separately with `Ctrl+S` or `⌘S`. Review and merge conflict copies manually. Room archives, metadata, logs and screenshots can contain private tokens and source code. Keep them out of public issues.

## Development

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
pnpm --dir frontend test
pnpm --dir frontend build
```

For live UI development, keep the Rust service running and use `pnpm --dir frontend dev --host 127.0.0.1` in a second terminal. Open [http://127.0.0.1:1420](http://127.0.0.1:1420/).

Further documentation is in Chinese. See the [user guide](docs/guide.md), [architecture](docs/architecture.md), [contributing guide](CONTRIBUTING.md) and [security policy](SECURITY.md). Please use a private maintainer channel for sensitive reports.

## License

[MIT](LICENSE). Thanks to henggi, lord-of-vaegirs and ycl-berserk for their early contributions.
