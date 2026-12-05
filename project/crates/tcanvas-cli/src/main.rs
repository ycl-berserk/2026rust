mod app;
mod input;
mod ui;

use app::App;
use clap::Parser;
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
use tcanvas_core::{default_room_file, load_state, RoomState};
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
}

#[derive(Parser, Debug)]
#[command(
    name = "tcanvas",
    about = "Decentralized LAN multiplayer terminal collaborative infinite canvas"
)]
struct Args {
    /// Shared room token for LAN discovery & SHA-256 authentication.
    #[arg(long)]
    room: String,

    /// Local collaborator display name.
    #[arg(long)]
    name: String,

    /// Path to the local `.tcanvas` persistence file.
    #[arg(long)]
    file: Option<PathBuf>,

    /// UDP port for LAN peer discovery beacons.
    #[arg(long, default_value_t = DEFAULT_UDP_PORT)]
    udp_port: u16,

    /// Optional direct TCP peer address (`ip:port`) to dial immediately.
    #[arg(long)]
    connect: Option<SocketAddr>,
}

#[tokio::main]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("tcanvas error: {err}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), CliError> {
    let args = Args::parse();
    let save_path = args.file.unwrap_or_else(|| default_room_file(&args.room));
    let initial_state = if save_path.exists() {
        load_state(&save_path)?
    } else {
        RoomState::new(&args.room)
    };

    let node_id = Uuid::new_v4().to_string();
    let token_hash = hash_token(&args.room);
    let state = Arc::new(RwLock::new(initial_state));
    let (peer_manager, mut net_rx) =
        PeerManager::new(node_id.clone(), args.name.clone(), token_hash);

    let _tcp_port = peer_manager
        .start_lan_services(args.udp_port, Arc::clone(&state))
        .await?;

    if let Some(addr) = args.connect {
        let _ = peer_manager.connect_addr(addr, Arc::clone(&state)).await;
    }

    let launch_cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let (pty_notify_tx, mut pty_notify_rx) = mpsc::unbounded_channel();

    let mut app = App::new(
        node_id,
        args.name,
        Arc::clone(&state),
        peer_manager,
        save_path,
        launch_cwd,
        pty_notify_tx,
    );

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

    res
}

async fn run_event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    net_rx: &mut mpsc::UnboundedReceiver<tcanvas_net::NetEvent>,
    pty_notify_rx: &mut mpsc::UnboundedReceiver<Uuid>,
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
            Some(ev) = ev_rx.recv() => {
                input::handle_event(app, ev).await;
            }
            Some(net_ev) = net_rx.recv() => {
                app.handle_net_event(net_ev).await;
            }
            Some(widget_id) = pty_notify_rx.recv() => {
                app.sync_pty_screen(widget_id).await;
            }
            _ = tick.tick() => {
                if app.dirty && app.last_dirty_at.elapsed() >= Duration::from_millis(800) {
                    let _ = app.save_now().await;
                }
            }
        }
    }

    Ok(())
}
