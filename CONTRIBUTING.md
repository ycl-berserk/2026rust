# 参与 TCanvas 开发

[项目首页](README.md) · [用户手册](docs/guide.md) · [架构与同步机制](docs/architecture.md) · [安全说明](SECURITY.md)

第一次参与可以从复现一个操作问题、补一条回归测试或修正文档开始。改动涉及存档格式、网络协议或终端权限时，请先说明使用场景和旧版本会受到的影响，方便大家一起确定方案。

## 准备开发环境

在仓库根目录运行下列命令。Rust 使用 stable，并准备好系统链接器。Windows 上使用 MSVC 时需要 C++ 构建工具和 Windows SDK，使用 GNU 工具链时请让 MinGW 工具可用。Web 开发使用 Node.js 24 和 [package.json](frontend/package.json) 指定的 pnpm 10。只改 Rust 时可以跳过前端安装。

```sh
rustup component add rustfmt clippy
pnpm --dir frontend install --frozen-lockfile
```

### 运行开发服务器

在第一个终端启动 Rust 服务。先将引号中的文字换成新的随机口令。请使用专门的测试目录和无敏感信息的样本。

```sh
cargo run --locked -p tcanvas-cli -- --bind 127.0.0.1 --room "替换为私有随机口令"
```

在第二个终端启动 Vite。开发模式从 Vite 加载前端，首次运行 Rust 时可以暂时忽略缺少 `frontend/dist` 的提示。

```sh
pnpm --dir frontend dev --host 127.0.0.1
```

打开 [开发页面](http://127.0.0.1:1420/)。若将 Rust 服务改为 `--port 9529`，访问 [带端口参数的页面](http://127.0.0.1:1420/?bridge=9529)。只有 Vite 时无法验证终端、节点同步和工作区文件写回。

## 从哪里改起

| 要修改的功能 | 主要代码 | 建议验证 |
| --- | --- | --- |
| 编辑器、绘图、跟随、离线草稿 | [React 组件](frontend/src/components/) 和 [前端状态与事件](frontend/src/lib/) | 在相邻的 `*.test.mjs` 增加用例，检查中英文界面 |
| 命令行参数、TUI 模式切换 | [tcanvas-cli](crates/tcanvas-cli/src/) | 测试参数解析、焦点切换和退出保存 |
| HTTP、SSE、文件保存与终端访问 | [tcanvas-desktop](crates/tcanvas-desktop/src/) | 对照 [bridge.ts](frontend/src/lib/bridge.ts) 检查两端数据格式 |
| 数据合并与存档 | [tcanvas-core](crates/tcanvas-core/src/) | 测试乱序、重复操作、冲突副本和重启 |
| 节点协议、增量消息 | [tcanvas-net](crates/tcanvas-net/src/) | 用[内存传输测试](crates/tcanvas-net/tests/)覆盖首次连接、重连和旧版节点 |
| PTY 会话与终端显示 | [tcanvas-pty](crates/tcanvas-pty/src/) | 检查 ANSI 输出、终端尺寸变化和进程退出 |

## 提交前检查

[CI](.github/workflows/ci.yml) 在 Windows 和 Linux 运行 Rust 检查，在 Linux 运行前端测试和生产构建。本地按改动范围运行相应命令。

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

```sh
pnpm --dir frontend test
pnpm --dir frontend build
```

- Rust 工作区禁用 `unwrap()` 和 `expect()`。用 `Result` 保留错误上下文，测试也可以返回 `Result`。
- 前端测试由 Node 直接加载 TypeScript，生产构建包括 `tsc -b`。更新依赖时同步提交相应的锁文件。
- 涉及协作时，按[双节点演练](docs/guide.md#一台电脑演练双节点协作)使用两个独立存档。先在 A 新建窗口，确认 B 收到。再从 B 移动窗口并编辑，在 A 刷新后检查内容与布局。涉及存档时还要重启进程验证。
- UI 改动可附演示截图，使用虚构数据。请检查截图、日志和暂存区，移除口令、网络地址、个人路径与房间内容。

## 提交反馈与合并请求

报告问题时，写明版本或提交号、操作系统、运行模式、最短复现步骤、期望结果和实际结果。网络问题请说明两个浏览器是否连接同一个服务。涉及敏感信息时，按[私密报告流程](SECURITY.md#私下报告问题)联系维护者。

每个合并请求尽量只处理一个问题。说明为什么要改、如何验证，以及哪些平台尚未测试。如果改变了命令、交互或用户数据格式，请同步更新[中文首页](README.md)、[英文首页](README.en.md)和相关文档。

## 维护官网

[官网](https://ycl-berserk.github.io/2026rust/)的静态文件位于 `docs/`。推送到 `feat/tcanvas-rs` 后，[Pages 工作流](.github/workflows/pages.yml)会构建[在线体验](https://ycl-berserk.github.io/2026rust/demo/)并发布整个目录。本地预览时，从仓库根目录运行以下命令，然后打开 [首页](http://127.0.0.1:8080/) 或 [体验房间](http://127.0.0.1:8080/demo/)。

```sh
pnpm --dir frontend install --frozen-lockfile
pnpm --dir frontend build:demo
python -m http.server 8080 --bind 127.0.0.1 --directory docs
```

`frontend/src/demo/` 复用 Web 客户端，以内存房间和模拟终端代替后端。刷新页面会重置房间。试玩页不连接 Rust 服务，不执行命令。`docs/demo/` 是生成目录，请在源码中修改。

修改快捷键或命令时，请同步更新 [操作手册数据](docs/manual.json) 和 [用户手册](docs/guide.md)。站内资源使用相对路径，以便在 `/2026rust/` 下加载。宣传片、封面和中文字幕位于 `docs/assets/study*`。

## 致谢

感谢 henggi、lord-of-vaegirs 和 ycl-berserk 对早期版本的贡献。
