//! `tcanvas-desktop` — Standalone binary entry point for the TCanvas Web / Desktop backend.

use clap::Parser;
use std::net::SocketAddr;
use std::path::PathBuf;
use tcanvas_desktop::{backend, run_web_server, WebServerConfig};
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
    /// HTTP/SSE bind address. Use 127.0.0.1 to restrict browser access to this machine.
    /// Anyone who can reach the bridge can use host files and terminals. P2P is separate.
    #[arg(long, default_value = "0.0.0.0")]
    bind: String,
    /// Local HTTP/SSE bridge port for the TCanvas web/Tauri frontend.
    #[arg(long, alias = "port", default_value_t = 9528)]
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
    /// Optional explicit directory containing built `frontend/dist` static assets.
    #[arg(long)]
    frontend_dir: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    run_web_server(WebServerConfig {
        room: args.room,
        name: args.name,
        bind: args.bind,
        bridge_port: args.bridge_port,
        udp_port: args.udp_port,
        cwd: args.cwd,
        file: args.file,
        connect: args.connect,
        frontend_dir: args.frontend_dir,
    })
    .await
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
