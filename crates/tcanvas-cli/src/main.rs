mod app;
mod input;
mod ui;

use app::{App, PtyEvent};
use clap::{Parser, ValueEnum};
use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tcanvas_core::open_room;
use tcanvas_desktop::{backend as desktop_backend, run_web_server, WebServerConfig};
use tcanvas_net::{hash_token, PeerManager, DEFAULT_UDP_PORT};
use thiserror::Error;
use tokio::sync::{mpsc, RwLock};
use tokio::time::interval;
use uuid::Uuid;

#[derive(Debug, Error)]
enum CliError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("core error: {0}")]
    Core(#[from] tcanvas_core::CoreError),
    #[error("network error: {0}")]
    Net(#[from] tcanvas_net::NetError),
    #[error("{0}")]
    Web(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum LaunchMode {
    /// Launch the local Web/Desktop infinite canvas server (default).
    Web,
    /// Launch the classic full-screen terminal TUI.
    Tui,
}

#[derive(Parser, Debug)]
#[command(
    name = "tcanvas",
    about = "TCanvas — Local-first collaborative canvas with shared terminals (Web & TUI)"
)]
struct Args {
    /// Launch interface mode: `web` (default) or `tui`.
    #[arg(long, value_enum, default_value_t = LaunchMode::Web)]
    mode: LaunchMode,

    /// Shortcut for `--mode web`.
    #[arg(long, conflicts_with_all = ["tui", "mode"])]
    web: bool,

    /// Shortcut for `--mode tui`.
    #[arg(long, conflicts_with_all = ["web", "mode"])]
    tui: bool,

    /// Shared room token for LAN discovery & SHA-256 authentication.
    #[arg(long)]
    room: Option<String>,

    /// Local collaborator display name.
    #[arg(long, value_parser = desktop_backend::parse_user_name)]
    name: Option<String>,

    /// Path to the local `.tcanvas` persistence file.
    #[arg(long)]
    file: Option<PathBuf>,

    /// UDP port for LAN peer discovery beacons.
    #[arg(long, default_value_t = DEFAULT_UDP_PORT)]
    udp_port: u16,

    /// Optional direct TCP peer address (`ip:port`) to dial immediately.
    #[arg(long)]
    connect: Option<SocketAddr>,

    /// [Web mode] HTTP/SSE bind address. Use 127.0.0.1 to restrict browser access to this machine.
    /// Anyone who can reach the bridge can use host files and terminals. P2P is separate.
    #[arg(long, default_value = "0.0.0.0")]
    bind: String,

    /// [Web mode] Local HTTP/SSE port for the TCanvas web frontend.
    #[arg(long, alias = "port", default_value_t = 9528)]
    bridge_port: u16,

    /// Working directory for room storage and local shells. Does not sandbox commands.
    #[arg(long)]
    cwd: Option<PathBuf>,

    /// [Web mode] Explicit directory containing built `frontend/dist` static assets.
    #[arg(long)]
    frontend_dir: Option<PathBuf>,
}

impl Args {
    fn effective_mode(&self) -> LaunchMode {
        if self.tui {
            LaunchMode::Tui
        } else if self.web {
            LaunchMode::Web
        } else {
            self.mode
        }
    }
}

#[tokio::main]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("TCanvas error: {err}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), CliError> {
    let args = Args::parse();
    match args.effective_mode() {
        LaunchMode::Web => run_web_server(WebServerConfig {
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
        .map_err(|e| CliError::Web(e.to_string())),
        LaunchMode::Tui => run_tui(args).await,
    }
}

fn default_tui_name() -> String {
    std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .ok()
        .and_then(|raw| desktop_backend::parse_user_name(&raw).ok())
        .unwrap_or_else(|| String::from("local"))
}

async fn run_tui(args: Args) -> Result<(), CliError> {
    let launch_cwd = match args.cwd {
        Some(dir) => std::path::absolute(dir)?,
        None => std::env::current_dir()?,
    };
    let explicit_file = args.file.map(std::path::absolute).transpose()?;
    let (room_token, selected_file) =
        desktop_backend::RecentRooms::select(&launch_cwd, args.room, explicit_file)
            .map_err(|e| CliError::Web(e.to_string()))?;
    let user_name = args.name.unwrap_or_else(default_tui_name);
    let (save_path, initial_state) = open_room(&launch_cwd, &room_token, selected_file)?;

    let node_id = Uuid::new_v4().to_string();
    let token_hash = hash_token(&room_token);
    let state = Arc::new(RwLock::new(initial_state));
    let (peer_manager, mut net_rx) =
        PeerManager::new(node_id.clone(), user_name.clone(), token_hash);

    let _tcp_port = peer_manager
        .start_lan_services(args.udp_port, Arc::clone(&state))
        .await?;

    if let Some(addr) = args.connect {
        let _ = peer_manager.connect_addr(addr, Arc::clone(&state)).await;
    }

    let (pty_notify_tx, mut pty_notify_rx) = mpsc::unbounded_channel();

    let mut app = App::new(
        node_id,
        user_name,
        Arc::clone(&state),
        peer_manager,
        save_path,
        launch_cwd,
        pty_notify_tx,
    )
    .await;

    // Setup terminal raw mode
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = run_event_loop(&mut terminal, &mut app, &mut net_rx, &mut pty_notify_rx).await;

    // Always restore terminal state cleanly
    let _ = disable_raw_mode();
    let _ = execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    );
    let _ = terminal.show_cursor();

    if app.dirty {
        app.save_now().await.map_err(io::Error::other)?;
    }
    res
}

async fn run_event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    net_rx: &mut mpsc::UnboundedReceiver<tcanvas_net::NetEvent>,
    pty_notify_rx: &mut mpsc::UnboundedReceiver<PtyEvent>,
) -> Result<(), CliError> {
    let (ev_tx, mut ev_rx) = mpsc::unbounded_channel::<Event>();
    std::thread::spawn(move || {
        while let Ok(ev) = event::read() {
            if ev_tx.send(ev).is_err() {
                break;
            }
        }
    });
    let mut tick = interval(Duration::from_millis(50));

    loop {
        if app.should_quit {
            break;
        }

        let size = terminal.size()?;
        app.screen_size = (size.width, size.height);
        let snapshot = app.state.read().await.clone();
        let peer_count = app.peer_manager.peer_count().await;
        terminal.draw(|frame| ui::render_ui(frame, app, &snapshot, peer_count))?;

        tokio::select! {
            ev = ev_rx.recv() => {
                let Some(ev)=ev else {break};
                input::handle_event(app, ev).await;
            }
            Some(net_ev) = net_rx.recv() => {
                app.handle_net_event(net_ev).await;
            }
            Some(event) = pty_notify_rx.recv() => {
                match event {
                    PtyEvent::Screen(id)=>app.sync_pty_screen(id).await,
                    PtyEvent::Exited(id)=>{
                        app.sync_pty_screen(id).await;
                        app.stop_shell(id).await;
                    }
                }
            }
            _ = tick.tick() => {
                if app.save_due(std::time::Instant::now()) {
                    if let Err(e)=app.save_now().await {
                        app.status_message=format!("Auto-save failed. Retrying in 2 seconds. {e}");
                    }
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_defaults_to_web_mode_and_supports_tui_flags() -> Result<(), clap::Error> {
        let default_args = Args::try_parse_from(["tcanvas"])?;
        assert_eq!(default_args.effective_mode(), LaunchMode::Web);
        assert_eq!(default_args.bridge_port, 9528);

        let web_custom = Args::try_parse_from([
            "tcanvas",
            "--room",
            "team-room",
            "--bind",
            "127.0.0.1",
            "--port",
            "9530",
        ])?;
        assert_eq!(web_custom.effective_mode(), LaunchMode::Web);
        assert_eq!(web_custom.room.as_deref(), Some("team-room"));
        assert_eq!(web_custom.bind, "127.0.0.1");
        assert_eq!(web_custom.bridge_port, 9530);

        let tui_flag =
            Args::try_parse_from(["tcanvas", "--tui", "--room", "demo", "--name", "小林"])?;
        assert_eq!(tui_flag.effective_mode(), LaunchMode::Tui);
        assert_eq!(tui_flag.name.as_deref(), Some("小林"));

        let tui_mode = Args::try_parse_from(["tcanvas", "--mode", "tui", "--room", "demo"])?;
        assert_eq!(tui_mode.effective_mode(), LaunchMode::Tui);

        assert!(Args::try_parse_from(["tcanvas", "--web", "--tui"]).is_err());
        Ok(())
    }
}
