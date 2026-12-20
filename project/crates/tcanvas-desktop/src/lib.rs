//! `tcanvas-desktop` — Local desktop/web bridge backend connecting `tcanvas-core`,
//! `tcanvas-net`, and `tcanvas-pty` to the infinite canvas web frontend.

pub mod backend;
pub mod http_bridge;

use backend::WorkspaceBackend;
use std::net::SocketAddr;
use std::path::PathBuf;

/// Runtime configuration for launching the TCanvas Web / Desktop HTTP+SSE backend.
#[derive(Debug, Clone)]
pub struct WebServerConfig {
    /// Optional shared room token. When omitted, reuses the most recent room or generates one.
    pub room: Option<String>,
    /// Optional local collaborator display name.
    pub name: Option<String>,
    /// HTTP/SSE bind address (e.g. `0.0.0.0` or `127.0.0.1`).
    pub bind: String,
    /// HTTP/SSE bridge port (default `9528`).
    pub bridge_port: u16,
    /// LAN UDP discovery port.
    pub udp_port: u16,
    /// Optional workspace root directory for local PTY shells and file write-back.
    pub cwd: Option<PathBuf>,
    /// Optional `.tcanvas` persistence file path.
    pub file: Option<PathBuf>,
    /// Optional direct TCP peer address (`IP:PORT`) to dial immediately.
    pub connect: Option<SocketAddr>,
    /// Optional explicit directory containing built `frontend/dist` static assets.
    pub frontend_dir: Option<PathBuf>,
}

/// Start the TCanvas Web / Desktop backend server and wait until a shutdown signal arrives.
pub async fn run_web_server(cfg: WebServerConfig) -> Result<(), Box<dyn std::error::Error>> {
    let cwd = match cfg.cwd {
        Some(dir) => std::path::absolute(dir)?,
        None => std::env::current_dir()?,
    };

    let file = cfg.file.map(std::path::absolute).transpose()?;
    let (room, file) = backend::RecentRooms::select(&cwd, cfg.room, file)?;
    let backend =
        WorkspaceBackend::start(room, cfg.name, cfg.udp_port, cwd, file, cfg.connect).await?;

    let status = backend.status().await;
    println!(
        "[tcanvas-desktop] os={} room=#{} user={} p2p={}:{} cwd={}",
        status.os_kind,
        status.room_token,
        status.user_name,
        status.lan_ip,
        status.tcp_port,
        status.workspace_dir
    );
    println!("[tcanvas-desktop] file={}", status.room_file);

    tokio::select! {
        result = http_bridge::serve_http_bridge_with_frontend(
            backend.clone(),
            &cfg.bind,
            cfg.bridge_port,
            cfg.frontend_dir,
        ) => result?,
        result = shutdown_signal() => result?,
    }
    backend.kill_pty(None).await?;
    backend.save_room_now().await?;
    Ok(())
}

async fn shutdown_signal() -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut terminate = signal(SignalKind::terminate())?;
        let mut hangup = signal(SignalKind::hangup())?;
        tokio::select! {
            result = tokio::signal::ctrl_c() => result,
            _ = terminate.recv() => Ok(()),
            _ = hangup.recv() => Ok(()),
        }
    }
    #[cfg(not(unix))]
    tokio::signal::ctrl_c().await
}
