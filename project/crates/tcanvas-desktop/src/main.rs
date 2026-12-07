//! `tcanvas-desktop` — Local desktop bridge and Tauri v2 backend service.

pub mod backend;
pub mod http_bridge;

use backend::WorkspaceBackend;
use clap::Parser;
use std::net::SocketAddr;
use std::path::PathBuf;
use tcanvas_net::DEFAULT_UDP_PORT;

#[derive(Debug, Parser)]
#[command(
    name = "tcanvas-desktop",
    about = "TCanvas local Rust backend (LAN P2P + portable-pty + atomic local file sync)"
)]
struct Args {
    /// Shared room token (SHA-256 authenticated across LAN peers).
    #[arg(long, default_value = "rust-p2p")]
    room: String,
    /// Local user display name.
    #[arg(long, default_value = "Alice")]
    name: String,
    /// HTTP/SSE bridge bind address (`0.0.0.0` enables LAN browser access from Mac/Windows/Huawei).
    #[arg(long, default_value = "0.0.0.0")]
    bind: String,
    /// Local HTTP/SSE bridge port for the TCanvas web/Tauri frontend.
    #[arg(long, default_value_t = 9528)]
    bridge_port: u16,
    /// LAN UDP discovery port.
    #[arg(long, default_value_t = DEFAULT_UDP_PORT)]
    udp_port: u16,
    /// Workspace root directory for local PTY shells and file write-back.
    #[arg(long)]
    cwd: Option<PathBuf>,
    /// Optional `.tcanvas` persistence file path.
    #[arg(long)]
    file: Option<PathBuf>,
    /// Optional direct TCP peer address (`IP:PORT`) for cross-subnet or localhost testing.
    #[arg(long)]
    connect: Option<SocketAddr>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let cwd = match args.cwd {
        Some(dir) => dir,
        None => std::env::current_dir()?,
    };

    let backend = WorkspaceBackend::start(
        args.room.clone(),
        args.name.clone(),
        args.udp_port,
        cwd.clone(),
        args.file,
        args.connect,
    )
    .await?;

    let status = backend.status().await;
    println!(
        "[tcanvas-desktop] os={} room=#{} user={} p2p={}:{} web=http://{}:{} cwd={}",
        status.os_kind,
        status.room_token,
        status.user_name,
        status.lan_ip,
        status.tcp_port,
        status.lan_ip,
        args.bridge_port,
        status.workspace_dir
    );

    http_bridge::serve_http_bridge(backend, &args.bind, args.bridge_port).await?;
    Ok(())
}
