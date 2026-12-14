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
    #[arg(long)]
    room: Option<String>,
    /// Optional local display name. When omitted, choose a name in the web UI.
    #[arg(long, value_parser = backend::parse_user_name)]
    name: Option<String>,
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
        Some(dir) => std::path::absolute(dir)?,
        None => std::env::current_dir()?,
    };

    let file = args.file.map(std::path::absolute).transpose()?;
    let (room, file) = backend::RecentRooms::select(&cwd, args.room, file)?;
    let backend = WorkspaceBackend::start(
        room,
        args.name.clone(),
        args.udp_port,
        cwd.clone(),
        file,
        args.connect,
    )
    .await?;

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
        result=http_bridge::serve_http_bridge(backend.clone(), &args.bind, args.bridge_port)=>result?,
        result=shutdown_signal()=>result?,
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
            result=tokio::signal::ctrl_c()=> result,
            _=terminate.recv()=>Ok(()),
            _=hangup.recv()=>Ok(()),
        }
    }
    #[cfg(not(unix))]
    tokio::signal::ctrl_c().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_name_is_optional_and_validated() -> Result<(), clap::Error> {
        assert!(Args::try_parse_from(["tcanvas-desktop"])?.name.is_none());
        let chosen = Args::try_parse_from(["tcanvas-desktop", "--name", "  小 明  "])?;
        assert_eq!(chosen.name.as_deref(), Some("小 明"));
        assert!(backend::parse_user_name("   ").is_err());
        assert!(backend::parse_user_name("a\nb").is_err());
        assert!(backend::parse_user_name(&"同".repeat(24)).is_ok());
        assert!(backend::parse_user_name(&"同".repeat(25)).is_err());
        Ok(())
    }
}
