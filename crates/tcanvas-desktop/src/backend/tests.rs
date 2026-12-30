use super::*;
use tokio::time::{sleep, timeout};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
async fn late_join_replays_chat_and_live_output_then_releases_deleted_shell() -> TestResult {
    let left = Workspace::new()?;
    let right = Workspace::new()?;
    let (host, mut h_rx) =
        WorkspaceBackend::prepare("room".into(), Some("Alice".into()), left.0.clone(), None)?;
    let (peer, mut p_rx) =
        WorkspaceBackend::prepare("room".into(), Some("Bob".into()), right.0.clone(), None)?;
    let a = Arc::new(host);
    let b = Arc::new(peer);
    a.send_chat("#abc".into(), "history".into(), None).await;
    let shell = a
        .spawn_pty(None, "Alice".into(), 0, 0, 640, 400, 24, 80)
        .await?;
    let id = shell.id;
    // The relay lets us drop just the LAN connection while keeping both
    // backends and the real host PTY alive.
    let (x, mut upstream) = tokio::io::duplex(4096);
    let (mut downstream, y) = tokio::io::duplex(4096);
    let relay =
        tokio::spawn(
            async move { tokio::io::copy_bidirectional(&mut upstream, &mut downstream).await },
        );
    let (r1, r2) = tokio::join!(
        a.peers.attach_stream(x, a.state.clone()),
        b.peers.attach_stream(y, b.state.clone())
    );
    r1?;
    r2?;
    let host = a.clone();
    let peer = b.clone();
    let host_events = tokio::spawn(async move {
        while let Some(ev) = h_rx.recv().await {
            host.handle_net_event(ev).await;
        }
    });
    let peer_events = tokio::spawn(async move {
        while let Some(ev) = p_rx.recv().await {
            peer.handle_net_event(ev).await;
        }
    });
    timeout(Duration::from_secs(10), async {
        while b.session_id(id).is_none() || b.chat_history.read().await.is_empty() {
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await?;
    let session = b.session_id(id).ok_or("missing remote session")?;
    assert_eq!(Some(session.clone()), a.session_id(id));
    let (tab, _) = a.open_presence_session().await;
    report_cursor(&a, tab, None).await;
    timeout(Duration::from_secs(2), async {
        while b.current_presences().await.is_empty() {
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await?;
    a.close_presence_session(tab).await;
    timeout(Duration::from_secs(2), async {
        while !b.current_presences().await.is_empty() {
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await?;
    // A browser leaving has no effect on the backend's running process.
    assert_eq!(b.session_id(id).as_deref(), Some(session.as_str()));
    let mut status = b.subscribe();
    relay.abort();
    timeout(Duration::from_secs(2), async {
        while let Ok(ev) = status.recv().await {
            if matches!(ev, BackendEvent::ShellStatus { .. }) {
                break;
            }
        }
        while a.peers.peer_count().await != 0 {
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await?;
    assert_eq!(
        serde_json::to_value(b.full_state().await.shell_sessions[&id].clone())?["state"],
        "offline"
    );
    assert!(b.write_pty_input(id, b"x", Some(&session)).await.is_err());
    let (x, y) = tokio::io::duplex(4096);
    let (r1, r2) = tokio::join!(
        a.peers.attach_stream(x, a.state.clone()),
        b.peers.attach_stream(y, b.state.clone())
    );
    r1?;
    r2?;
    timeout(Duration::from_secs(2), async {
        while b.session_id(id).is_none() {
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await?;
    assert_eq!(b.session_id(id).as_deref(), Some(session.as_str()));
    b.write_pty_input(id, b"echo shared_checkpoint\r", Some(&session))
        .await?;
    timeout(Duration::from_secs(10),async{
        while !matches!(&b.state.read().await.widgets[&id].kind,WidgetKind::Shell{screen_lines,..} if screen_lines.iter().any(|line|line.contains("shared_checkpoint"))){
            sleep(Duration::from_millis(25)).await;
        }
    }).await?;
    b.delete_widget(id).await?;
    timeout(Duration::from_secs(10), async {
        while a.state.read().await.widgets.contains_key(&id) {
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await?;
    assert!(a.ptys.lock().is_ok_and(|p| p.is_empty()));
    host_events.abort();
    peer_events.abort();
    Ok(())
}

#[test]
fn markdown_format_preserves_line_endings_and_trailing_blanks() {
    let source = "before  \r\n|a|b|\r\n|---|---|\n|x|y|  \r\n\r\n";
    assert_eq!(
        WorkspaceBackend::format_markdown(source),
        "before  \r\n| a   | b   |\r\n| --- | --- |\n| x   | y   |  \r\n\r\n"
    );
    let plain = "plain text  \r\n\n";
    assert_eq!(WorkspaceBackend::format_markdown(plain), plain);
}

struct Workspace(PathBuf);

async fn report_cursor(b: &WorkspaceBackend, session: Uuid, guest: Option<Uuid>) {
    report_position(b, session, guest, 1, None, false).await;
}

async fn report_position(
    b: &WorkspaceBackend,
    session: Uuid,
    guest: Option<Uuid>,
    x: i64,
    seq: Option<u64>,
    idle: bool,
) {
    let author = guest.map(|id| BrowserGuest {
        id,
        name: "Guest".to_owned(),
    });
    b.broadcast_presence(
        "#abcdef".into(),
        x,
        2,
        3,
        4,
        1000,
        None,
        0,
        1,
        String::new(),
        author,
        Some(session),
        seq,
        idle,
        true,
    )
    .await;
}

#[tokio::test]
async fn presence_stream_detects_silent_loss_then_immediate_eof_after_resume() -> TestResult {
    use tokio::io::{AsyncBufReadExt, BufReader};
    use tokio::net::{TcpListener, TcpStream};
    let dir = Workspace::new()?;
    let backend = dir.open()?;
    backend.start_presence_expiry();
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let svc = Arc::clone(&backend);
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await?;
        crate::http_bridge::stream_sse(&mut stream, svc, None).await
    });
    let mut lines = BufReader::new(TcpStream::connect(addr).await?).lines();
    let session_id = loop {
        let line = timeout(Duration::from_secs(2), lines.next_line())
            .await??
            .ok_or("no session")?;
        if let Some(json) = line.strip_prefix("data: ") {
            let event: serde_json::Value = serde_json::from_str(json)?;
            assert_eq!(event["type"], "presence_session");
            assert_eq!(event["node_id"], backend.node_id);
            break serde_json::from_value(event["session_id"].clone())?;
        }
    };
    report_cursor(&backend, session_id, None).await;
    assert_eq!(backend.current_presences().await.len(), 1);
    timeout(Duration::from_secs(2), async {
        while let Some(line) = lines.next_line().await? {
            if line == "event: presence_ping" {
                assert_eq!(lines.next_line().await?.as_deref(), Some("data: {}"));
                return Ok::<_, std::io::Error>(());
            }
        }
        Err(std::io::ErrorKind::UnexpectedEof.into())
    })
    .await??;
    // Leave the TCP stream open but stop replying to pings. Check that the
    // departure is actually delivered on the event stream, not just in memory.
    report_position(&backend, session_id, None, 1, Some(1), true).await;
    let last_heartbeat = std::time::Instant::now();
    let departure = timeout(Duration::from_secs(6), async {
        while let Some(line) = lines.next_line().await? {
            if let Some(json) = line.strip_prefix("data: ") {
                let event: serde_json::Value = serde_json::from_str(json)?;
                if event["type"] == "peer_disconnected" {
                    return Ok::<_, std::io::Error>(event);
                }
            }
        }
        Err(std::io::ErrorKind::UnexpectedEof.into())
    })
    .await??;
    eprintln!(
        "Presence departure over SSE after {:?}",
        last_heartbeat.elapsed()
    );
    assert_eq!(departure["node_id"], backend.node_id);
    assert!(backend.current_presences().await.is_empty());
    report_position(&backend, session_id, None, 2, Some(2), false).await;
    assert_eq!(backend.current_presences().await.len(), 1);
    let mut updates = backend.subscribe();
    drop(lines);
    let event = timeout(Duration::from_secs(1), updates.recv()).await??;
    assert!(
        matches!(event, BackendEvent::PeerDisconnected { node_id } if node_id == backend.node_id)
    );
    assert!(backend.current_presences().await.is_empty());
    // A TCP reset is also a valid stream termination.
    let _ = server.await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn presence_without_eof_expires_in_under_four_seconds_and_can_resume() -> TestResult {
    let dir = Workspace::new()?;
    let b = dir.open()?;
    b.start_presence_expiry();
    let (tab, _) = b.open_presence_session().await;
    // Start just after a sweep to exercise the worst alignment.
    sleep(Duration::from_millis(10)).await;
    let guest = Uuid::new_v4();
    let start = tokio::time::Instant::now();
    report_position(&b, tab, Some(guest), 42, Some(2), false).await;
    let mut updates = b.subscribe();
    sleep(Duration::from_millis(3400)).await;
    assert_eq!(b.current_presences().await.len(), 1);
    // An out-of-order sample must not extend the deadline.
    report_position(&b, tab, Some(guest), 10, Some(1), true).await;
    let event = timeout(Duration::from_millis(500), updates.recv()).await??;
    assert!(
        matches!(event, BackendEvent::PeerDisconnected {node_id} if node_id == format!("web:{guest}"))
    );
    assert!((Duration::from_millis(3500)..Duration::from_secs(4)).contains(&start.elapsed()));
    assert!(b.current_presences().await.is_empty());
    sleep(Duration::from_secs(1)).await;
    assert!(updates.try_recv().is_err());
    report_position(&b, tab, Some(guest), 43, Some(3), true).await;
    assert_eq!(b.current_presences().await[0].world_x, 43);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn presence_heartbeats_keep_a_stationary_cursor_without_per_second_fanout() -> TestResult {
    let dir = Workspace::new()?;
    let b = dir.open()?;
    b.start_presence_expiry();
    let (tab, _) = b.open_presence_session().await;
    report_position(&b, tab, None, 10, Some(1), false).await;
    let mut updates = b.subscribe();
    for second in 1..=40 {
        sleep(Duration::from_secs(1)).await;
        report_position(&b, tab, None, 10, Some(second + 1), true).await;
        assert_eq!(b.current_presences().await.len(), 1);
        if second % 10 == 0 {
            assert!(matches!(
                updates.try_recv(),
                Ok(BackendEvent::ViewportPresence { .. })
            ));
        }
        assert!(updates.try_recv().is_err());
    }
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn presence_quiet_tab_takes_over_after_another_loses_its_heartbeat() -> TestResult {
    let dir = Workspace::new()?;
    let b = dir.open()?;
    b.start_presence_expiry();
    let (a, _) = b.open_presence_session().await;
    let (other, _) = b.open_presence_session().await;
    report_position(&b, a, None, 10, Some(1), false).await;
    let mut updates = b.subscribe();
    for seq in 1..=4 {
        sleep(Duration::from_secs(1)).await;
        report_position(&b, other, None, 20, Some(seq), true).await;
        let expected = if seq < 4 { 10 } else { 20 };
        assert_eq!(b.current_presences().await[0].world_x, expected);
    }
    assert!(matches!(
        updates.try_recv(),
        Ok(BackendEvent::ViewportPresence { .. })
    ));
    b.close_presence_session(other).await;
    assert!(matches!(
        updates.try_recv(),
        Ok(BackendEvent::PeerDisconnected { .. })
    ));
    b.close_presence_session(a).await;
    assert!(updates.try_recv().is_err());
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn presence_legacy_and_remote_guests_do_not_use_the_fast_local_timeout() -> TestResult {
    let dir = Workspace::new()?;
    let b = dir.open()?;
    b.start_presence_expiry();
    let (tab, _) = b.open_presence_session().await;
    b.broadcast_presence(
        "#abc".into(),
        0,
        0,
        0,
        0,
        1000,
        None,
        0,
        1,
        String::new(),
        None,
        Some(tab),
        Some(1),
        false,
        false,
    )
    .await;
    let mut remote = b.current_presences().await[0].clone();
    remote.node_id = format!("web:{}", Uuid::new_v4());
    b.receive_presence("another-bridge", remote).await;
    sleep(Duration::from_secs(11)).await;
    assert_eq!(b.current_presences().await.len(), 2);
    sleep(Duration::from_secs(25)).await;
    assert!(b.current_presences().await.is_empty());
    Ok(())
}

#[tokio::test]
async fn presence_tracks_last_tab_and_ignores_late_posts() -> TestResult {
    let dir = Workspace::new()?;
    let b = dir.open()?;
    let guest = Uuid::new_v4();
    let (a, _) = b.open_presence_session().await;
    report_cursor(&b, a, Some(guest)).await;
    let (c, snapshot) = b.open_presence_session().await;
    assert!(
        matches!(snapshot, BackendEvent::PresenceSession { presences, .. } if presences.len() == 1)
    );
    report_cursor(&b, c, Some(guest)).await;
    let mut updates = b.subscribe();
    b.close_presence_session(a).await;
    assert!(updates.try_recv().is_err());
    assert_eq!(b.current_presences().await.len(), 1);
    b.close_presence_session(c).await;
    assert!(
        matches!(updates.try_recv(), Ok(BackendEvent::PeerDisconnected {node_id}) if node_id == format!("web:{guest}"))
    );
    report_cursor(&b, c, Some(guest)).await;
    assert!(updates.try_recv().is_err());
    assert!(b.full_state().await.presences.is_empty());
    Ok(())
}

#[tokio::test]
async fn presence_idle_tabs_and_late_requests_cannot_move_the_active_cursor() -> TestResult {
    let dir = Workspace::new()?;
    let b = dir.open()?;
    let (a, _) = b.open_presence_session().await;
    let (other, _) = b.open_presence_session().await;
    report_position(&b, a, None, 5, Some(2), false).await;
    let mut updates = b.subscribe();
    report_position(&b, other, None, 20, Some(1), true).await;
    report_position(&b, a, None, 1, Some(1), false).await;
    assert!(updates.try_recv().is_err());
    assert_eq!(b.current_presences().await[0].world_x, 5);
    report_position(&b, other, None, 30, Some(2), false).await;
    report_position(&b, a, None, 6, Some(3), true).await;
    assert_eq!(b.current_presences().await[0].world_x, 30);
    b.close_presence_session(other).await;
    report_position(&b, a, None, 7, Some(4), true).await;
    assert_eq!(b.current_presences().await[0].world_x, 7);
    b.close_presence_session(a).await;
    assert!(b.current_presences().await.is_empty());
    Ok(())
}

#[tokio::test]
async fn presence_departure_is_scoped_to_the_sending_bridge() -> TestResult {
    let dir = Workspace::new()?;
    let b = dir.open()?;
    let guest = format!("web:{}", Uuid::new_v4());
    let post = |owner: &str, id: &str| NetEvent::Message {
        from_node_id: owner.into(),
        msg: WireMessage::ViewportPresence {
            node_id: id.into(),
            user_name: "Guest".into(),
            color: "#abc".into(),
            world_x: 1,
            world_y: 2,
            view_cx: 0,
            view_cy: 0,
            view_zoom_permille: 1000,
            active_widget_id: None,
            scroll_permille: 0,
            top_line: 1,
            label: String::new(),
        },
    };
    let leave = |owner: &str| NetEvent::Message {
        from_node_id: owner.into(),
        msg: WireMessage::PresenceLeft {
            node_id: guest.clone(),
        },
    };
    b.handle_net_event(post("host", &guest)).await;
    b.handle_net_event(leave("other")).await;
    assert_eq!(b.current_presences().await.len(), 1);
    b.handle_net_event(leave("host")).await;
    assert!(b.current_presences().await.is_empty());
    b.handle_net_event(post("host", &guest)).await;
    b.handle_net_event(post("host", "host")).await;
    b.handle_net_event(post("other", "other")).await;
    b.handle_net_event(NetEvent::PeerDisconnected {
        node_id: "host".into(),
    })
    .await;
    let left = b.current_presences().await;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].node_id, "other");
    Ok(())
}

impl Workspace {
    fn new() -> std::io::Result<Self> {
        let path = std::env::temp_dir().join(format!("tcanvas-desktop-test-{}", Uuid::new_v4()));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
    fn open(&self) -> Result<Arc<WorkspaceBackend>, BackendError> {
        let (svc, _) =
            WorkspaceBackend::prepare("room".into(), Some("Alice".into()), self.0.clone(), None)?;
        Ok(Arc::new(svc))
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn text(s: &str) -> WidgetKind {
    WidgetKind::Text {
        title: "Notes".into(),
        file_path: None,
        lines: vec![s.into()],
        cursor_row: 0,
        cursor_col: 0,
    }
}
async fn edit(
    b: &WorkspaceBackend,
    id: Option<Uuid>,
    s: &str,
    base: Option<&str>,
) -> Result<Widget, BackendError> {
    b.upsert_widget(id, 0, 0, 400, 200, None, text(s), base.map(String::from))
        .await
}

#[tokio::test]
async fn replayed_creation_cannot_overwrite_a_newer_document_or_revive_a_deletion() -> TestResult {
    let dir = Workspace::new()?;
    let b = dir.open()?;
    let id = Uuid::new_v4();
    let create = || WidgetUpsertReq {
        id: Some(id),
        x: 0,
        y: 0,
        width: 400,
        height: 250,
        z_index: None,
        kind: text("first"),
        create_only: true,
        base_content: None,
    };
    let original = b.save_widget(create()).await?;
    let mut events = b.subscribe();
    assert_eq!(b.save_widget(create()).await?, original);
    assert!(events.try_recv().is_err());
    let updated = edit(&b, Some(id), "teammate", Some("first")).await?;
    assert!(matches!(
        b.save_widget(create()).await,
        Err(BackendError::Conflict(_))
    ));
    assert_eq!(b.state.read().await.widgets[&id], updated);
    b.delete_widget(id).await?;
    assert!(matches!(
        b.save_widget(create()).await,
        Err(BackendError::Conflict(_))
    ));
    Ok(())
}

#[tokio::test]
async fn restart_and_merge_restore_clock_and_notify_only_committed_changes() -> TestResult {
    let dir = Workspace::new()?;
    let a = dir.open()?;
    a.clock.lock().map_err(|_| BackendError::Lock)?.witness(99);
    let note = edit(&a, None, "a", None).await?;
    a.send_chat("#fff".into(), "message".into(), None).await;
    a.save_room_now().await?;
    assert_eq!(
        RecentRooms::select(&dir.0, None, None)?,
        ("room".into(), Some(a.room_file.clone()))
    );
    let b = dir.open()?;
    assert_eq!(b.full_state().await.chat_messages.len(), 1);
    let mut events = b.subscribe();
    let unchanged = b.state.read().await.clone();
    b.merge_snapshot(unchanged).await;
    assert!(events.try_recv().is_err());
    let id = note.id;
    let next = edit(&b, Some(id), "b", Some("a")).await?;
    assert!(next.updated_ts > 100);
    assert!(
        matches!(events.try_recv(),Ok(BackendEvent::WidgetPatch{revision, ..}) if revision == Revision::from(&next))
    );
    assert!(matches!(
        edit(&b, Some(id), "stale", Some("a")).await,
        Err(BackendError::Conflict(_))
    ));
    let stale = SyncOp::DeleteWidget {
        id,
        lamport_ts: 1,
        node_id: "old".into(),
    };
    assert!(b.commit(stale, false, None).await.is_err());
    assert!(events.try_recv().is_err());
    assert_eq!(b.full_state().await.widgets, vec![next]);
    let other = Workspace::new()?;
    let c = other.open()?;
    c.merge_snapshot(b.state.read().await.clone()).await;
    c.move_resize_widget(id, 30, 20, 500, 250, 2).await?;
    assert!(matches!(c.full_state().await.widgets.first(),Some(w) if w.x==30));
    let updated = edit(&c, Some(id), "edited", Some("b")).await?;
    assert_eq!(updated.x, 30);
    c.delete_widget(id).await?;
    assert!(edit(&c, Some(id), "late edit", None).await.is_err());
    assert!(c.state.read().await.widgets.is_empty());
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn browser_handoff_replays_only_the_gap_or_resyncs_an_invalid_ticket() -> TestResult {
    let dir = Workspace::new()?;
    let b = dir.open()?;
    let w = edit(&b, None, &"x".repeat(80_000), None).await?;
    let full = b.snapshot_for_browser(true).await;
    let base = Revision::from(&w);
    assert_eq!(full.widgets, vec![w.clone()]);
    let revision = b
        .patch_widget(
            w.id,
            Some(base.clone()),
            WidgetChange::Text {
                patch: tcanvas_core::TextPatch {
                    from: 1,
                    to: 2,
                    insert: "Y".into(),
                },
            },
        )
        .await?;
    let (mut events, initial) = b.subscribe_events(full.event_ticket).await;
    assert!(initial.is_empty());
    let gap = events.try_recv()?;
    assert!(serde_json::to_vec(&gap)?.len() < 512);
    assert!(
        matches!(gap,BackendEvent::WidgetPatch{base:a,revision:z,..} if a==base && z==revision)
    );
    assert!(events.try_recv().is_err());
    b.move_resize_widget(w.id, 100, 100, 400, 300, 2).await?;
    assert!(matches!(
        events.try_recv(),
        Ok(BackendEvent::WidgetMoveResize { .. })
    ));
    let (_, again) = b.subscribe_events(full.event_ticket).await;
    assert!(matches!(
        again.first(),
        Some(BackendEvent::StateSnapshot { .. })
    ));
    let expired = b.snapshot_for_browser(true).await.event_ticket;
    tokio::time::advance(TICKET_LIFETIME).await;
    let (_, fallback) = b.subscribe_events(expired).await;
    assert!(matches!(
        fallback.first(),
        Some(BackendEvent::StateSnapshot { .. })
    ));
    let lagged = b.snapshot_for_browser(true).await.event_ticket;
    for _ in 0..=EVENT_CAPACITY {
        let _ = b.events_tx.send(BackendEvent::RoomSave {
            ok: true,
            error: None,
        });
    }
    let (_, fallback) = b.subscribe_events(lagged).await;
    assert!(matches!(
        fallback.first(),
        Some(BackendEvent::StateSnapshot { .. })
    ));
    Ok(())
}

#[tokio::test]
async fn merging_a_peer_sends_only_the_changed_fields_window_and_pixel() -> TestResult {
    let one = Workspace::new()?;
    let two = Workspace::new()?;
    let a = one.open()?;
    let b = two.open()?;
    let note = edit(&a, None, &"a".repeat(80_000), None).await?;
    let removed = edit(&a, None, "removed", None).await?;
    edit(&a, None, &"unrelated".repeat(20_000), None).await?;
    b.merge_snapshot(a.state.read().await.clone()).await;
    let mut updates = a.subscribe();
    b.patch_widget(
        note.id,
        Some(Revision::from(&note)),
        WidgetChange::Text {
            patch: tcanvas_core::TextPatch {
                from: 150,
                to: 151,
                insert: "文".into(),
            },
        },
    )
    .await?;
    b.move_resize_widget(note.id, 21, 19, 430, 200, 9).await?;
    let comment = b
        .add_comment(note.id, "#fff".into(), None, "review".into(), None)
        .await?;
    b.delete_widget(removed.id).await?;
    b.set_pixels_batch(vec![CanvasPixelPayload {
        x: 5,
        y: 6,
        color: Some(RgbColor { r: 1, g: 2, b: 3 }),
    }])
    .await?;
    a.merge_snapshot(b.state.read().await.clone()).await;
    let batch = updates.try_recv()?;
    assert!(serde_json::to_vec(&batch)?.len() < 2000);
    let BackendEvent::Batch { events } = batch else {
        return Err("missing change batch".into());
    };
    assert_eq!(events.len(), 5);
    assert!(events.iter().any(|e|matches!(e, BackendEvent::WidgetPatch { id, change:WidgetChange::Text{patch},.. } if *id==note.id && patch.insert=="文")));
    assert!(events
        .iter()
        .any(|e| matches!(e, BackendEvent::WidgetMoveResize { x: 21, y: 19, .. })));
    assert!(events
        .iter()
        .any(|e| matches!(e, BackendEvent::CommentAdded {comment:c,..} if c.id==comment.id)));
    assert!(events
        .iter()
        .any(|e| matches!(e, BackendEvent::WidgetDelete {id} if id==&removed.id.to_string())));
    assert!(events.iter().any(
        |e| matches!(e, BackendEvent::PixelsUpdated {pixels} if pixels.len()==1 && pixels[0].x==5)
    ));
    b.resolve_comment(note.id, comment.id, true).await?;
    a.merge_snapshot(b.state.read().await.clone()).await;
    assert!(matches!(
        updates.try_recv(),
        Ok(BackendEvent::CommentResolved { resolved: true, .. })
    ));
    a.merge_snapshot(b.state.read().await.clone()).await;
    assert!(updates.try_recv().is_err());
    assert_eq!(a.full_state().await.widgets, b.full_state().await.widgets);
    Ok(())
}

#[tokio::test]
async fn concurrent_edits_only_publish_the_winner_change_and_new_copy() -> TestResult {
    for incoming_wins in [true, false] {
        let dir = Workspace::new()?;
        let a = dir.open()?;
        let old = edit(&a, None, "old", None).await?;
        let mut remote = old.clone();
        remote.updated_by = "peer".into();
        remote.updated_ts += if incoming_wins { 10 } else { 1 };
        remote.kind = text("remote");
        let op = a.state.read().await.edit_op(remote);
        a.next_ts()?;
        let current = edit(&a, Some(old.id), "local", Some("old")).await?;
        edit(&a, None, &"unrelated".repeat(10_000), None).await?;
        let mut updates = a.subscribe();
        a.commit(op, false, None).await?;
        let event = updates.try_recv()?;
        assert!(serde_json::to_vec(&event)?.len() < 1500);
        let events = match event {
            BackendEvent::Batch { events } => events,
            other => vec![other],
        };
        assert_eq!(events.len(), if incoming_wins { 2 } else { 1 });
        assert!(events
            .iter()
            .any(|e| matches!(e, BackendEvent::WidgetUpsert{widget}
            if widget.id!=old.id && widget.title().starts_with("Conflict copy"))));
        if incoming_wins {
            assert!(
                matches!(&events[0],BackendEvent::WidgetPatch {base,..} if base==&Revision::from(&current))
            );
        }
        assert!(updates.try_recv().is_err());
    }
    Ok(())
}

#[tokio::test]
async fn patch_checks_revision_and_broadcasts_a_small_unicode_edit() -> TestResult {
    let dir = Workspace::new()?;
    let backend = dir.open()?;
    let tail = "end".repeat(25000);
    let note = edit(&backend, None, &format!("中🦀{tail}"), None).await?;
    let id = note.id;
    let base = Some(Revision::from(&note));
    backend.move_resize_widget(id, 77, 80, 400, 250, 3).await?;
    let mut events = backend.subscribe();
    let change = |to| WidgetChange::Text {
        patch: tcanvas_core::TextPatch {
            from: 1,
            to,
            insert: "🎨\n".into(),
        },
    };
    assert!(matches!(
        backend.patch_widget(id, base.clone(), change(2)).await,
        Err(BackendError::Conflict(_))
    ));
    let revision = backend.patch_widget(id, base.clone(), change(3)).await?;
    assert!(matches!(
        backend.patch_widget(id, base.clone(), change(3)).await,
        Err(BackendError::Conflict(_))
    ));
    let event = events.try_recv()?;
    assert!(serde_json::to_vec(&event)?.len() < 512);
    assert!(matches!(
        event, BackendEvent::WidgetPatch {base: prior, revision: after, change: WidgetChange::Text{patch}, ..}
        if Some(&prior) == base.as_ref() && after == revision && patch.from == 1 && patch.to == 3 && patch.insert == "🎨\n"
    ));
    assert!(events.try_recv().is_err());
    let state = backend.state.read().await;
    assert_eq!(state.widgets[&id].x, 77);
    assert!(
        matches!(&state.widgets[&id].kind, WidgetKind::Text {lines, ..}
        if lines == &["中🎨", &tail])
    );
    Ok(())
}

#[tokio::test]
async fn image_pins_merge_by_participant_and_exclude_the_image_from_events() -> TestResult {
    let dir = Workspace::new()?;
    let backend = dir.open()?;
    let kind = WidgetKind::Image {
        title: "diagram".into(),
        filename: "diagram.png".into(),
        data_url: "x".repeat(80000),
        pins: vec![],
    };
    let id = backend
        .upsert_widget(None, 0, 0, 300, 300, None, kind, None)
        .await?
        .id;
    let mut events = backend.subscribe();
    for (user, nx) in [("a", 100), ("b", 200), ("a", 300)] {
        let pin = tcanvas_core::ImagePin {
            version: None,
            id: user.into(),
            peer_id: user.into(),
            peer_name: user.into(),
            color: "#abc".into(),
            nx,
            ny: 40,
        };
        backend
            .patch_widget(id, None, WidgetChange::Pin { pin })
            .await?;
        let event = events.try_recv()?;
        assert!(matches!(event, BackendEvent::WidgetPatch { .. }));
        assert!(serde_json::to_vec(&event)?.len() < 512);
    }
    assert!(
        matches!(&backend.state.read().await.widgets[&id].kind, WidgetKind::Image{pins, ..}
        if pins.len() == 2 && pins[0].nx == 200 && pins[1].nx == 300)
    );
    Ok(())
}

#[tokio::test]
async fn image_pin_from_an_older_peer_publishes_the_merged_list() -> TestResult {
    let dir = Workspace::new()?;
    let backend = dir.open()?;
    let kind = WidgetKind::Image {
        title: "preview".into(),
        filename: "a.png".into(),
        data_url: "x".repeat(80_000),
        pins: vec![],
    };
    let original = backend
        .upsert_widget(None, 0, 0, 300, 300, None, kind, None)
        .await?;
    let id = original.id;
    let marker = |name: &str| tcanvas_core::ImagePin {
        id: name.into(),
        peer_id: name.into(),
        peer_name: name.into(),
        color: "#aaa".into(),
        nx: 10,
        ny: 20,
        version: None,
    };
    let mut other = original;
    other.updated_ts += 1;
    other.updated_by = "remote".into();
    if let WidgetKind::Image { pins, .. } = &mut other.kind {
        pins.push(marker("peer"));
    }
    let op = backend.state.read().await.edit_op(other);
    backend.next_ts()?;
    let current = backend
        .patch_widget(
            id,
            None,
            WidgetChange::Pin {
                pin: marker("local"),
            },
        )
        .await?;
    let mut events = backend.subscribe();
    backend.commit(op, false, None).await?;
    let event = events.try_recv()?;
    assert!(serde_json::to_vec(&event)?.len() < 1_000);
    assert!(matches!(event, BackendEvent::WidgetPatch {
        base, revision, change: WidgetChange::Pins { pins }, ..
    } if base == current && revision == current && pins.len() == 2 &&
        pins[0].peer_id == "peer" && pins[1].peer_id == "local"));
    Ok(())
}

#[tokio::test]
async fn ink_updates_project_once_and_clear_uses_one_broadcast_slot() -> TestResult {
    let dir = Workspace::new()?;
    let b = dir.open()?;
    let mut events = b.subscribe();
    let red = RgbColor { r: 200, g: 0, b: 0 };
    let blue = RgbColor { r: 0, g: 0, b: 240 };
    let point = |x| {
        vec![StrokePoint {
            x10: x * 40,
            y10: 0,
        }]
    };
    let a = b.upsert_stroke(None, red, 10, point(1)).await?;
    let c = b.upsert_stroke(None, blue, 10, point(1)).await?;
    assert_eq!(b.state.read().await.canvas.get_color(1, 0), Some(blue));
    for _ in 0..2 {
        assert!(matches!(
            events.try_recv(),
            Ok(BackendEvent::StrokeUpsert { .. })
        ));
    }
    b.delete_stroke(c.id).await?;
    assert_eq!(b.state.read().await.canvas.get_color(1, 0), Some(red));
    assert!(matches!(
        events.try_recv(),
        Ok(BackendEvent::StrokeDelete { .. })
    ));
    assert!(events.try_recv().is_err());
    b.upsert_stroke(Some(a.id), red, 10, point(3)).await?;
    assert_eq!(b.state.read().await.canvas.get_color(1, 0), None);
    b.set_pixels_batch(vec![CanvasPixelPayload {
        x: 3,
        y: 0,
        color: Some(blue),
    }])
    .await?;
    b.delete_stroke(a.id).await?;
    assert_eq!(b.state.read().await.canvas.get_color(3, 0), Some(blue));
    for x in 4..(4 + EVENT_CAPACITY as i64) {
        b.upsert_stroke(None, red, 10, point(x)).await?;
    }
    let mut clear = b.subscribe();
    b.clear_canvas_pixels().await?;
    let BackendEvent::Batch { events } = clear.try_recv()? else {
        return Err("expected clear batch".into());
    };
    assert_eq!(events.len(), EVENT_CAPACITY + 1);
    assert!(
        matches!(events.last(), Some(BackendEvent::PixelsUpdated{pixels}) if
        pixels.len()==1 && pixels[0].x==3 && pixels[0].color.is_none())
    );
    assert!(clear.try_recv().is_err());
    let full = b.full_state().await;
    assert!(full.pixels.is_empty() && full.strokes.is_empty());
    Ok(())
}

#[tokio::test]
async fn file_patch_checks_both_revisions_preserves_crlf_and_allows_retries() -> TestResult {
    use sha2::{Digest, Sha256};
    let dir = Workspace::new()?;
    let b = dir.open()?;
    let before = "🦀\n正文";
    let after = "🦀\n更新";
    let path = dir.0.join("doc.md");
    fs::write(&path, "🦀\r\n正文")?;
    let edit = || FilePatch {
        expected_sha256: format!("{:x}", Sha256::digest(before.as_bytes())),
        result_sha256: format!("{:x}", Sha256::digest(after.as_bytes())),
        patch: tcanvas_core::TextPatch {
            from: 3,
            to: 5,
            insert: "更新".into(),
        },
    };
    let mut wrong = edit();
    wrong.patch.insert = "wrong".into();
    assert!(matches!(
        b.patch_local_file("doc.md", wrong).await,
        Err(BackendError::Conflict(_))
    ));
    assert_eq!(fs::read_to_string(&path)?, "🦀\r\n正文");
    b.patch_local_file("doc.md", edit()).await?;
    b.patch_local_file("doc.md", edit()).await?;
    assert_eq!(fs::read_to_string(&path)?, "🦀\r\n更新");
    fs::write(&path, "external edit")?;
    assert!(matches!(
        b.patch_local_file("doc.md", edit()).await,
        Err(BackendError::Conflict(_))
    ));
    assert_eq!(fs::read_to_string(&path)?, "external edit");
    Ok(())
}

#[tokio::test]
async fn failed_save_retries_and_mount_rejects_external_changes() -> TestResult {
    let dir = Workspace::new()?;
    let b = dir.open()?;
    edit(&b, None, "abc", None).await?;
    fs::create_dir(&b.room_file)?;
    assert!(b.save_room_now().await.is_err());
    assert!(b.dirty.load(Ordering::Acquire));
    assert!(b.status().await.save_error.is_some());
    fs::remove_dir(&b.room_file)?;
    let (manual, auto) = tokio::join!(b.save_room_now(), b.save_room_now());
    manual?;
    auto?;
    assert!(!b.dirty.load(Ordering::Acquire));
    assert!(b.status().await.save_error.is_none());
    assert_eq!(dir.open()?.full_state().await.widgets.len(), 1);
    let path = dir.0.join("doc.md");
    fs::write(&path, "a\r\n")?;
    assert!(b
        .write_local_file("doc.md", "stale".into(), Some("old".into()))
        .await
        .is_err());
    assert_eq!(fs::read_to_string(&path)?, "a\r\n");
    b.write_local_file("doc.md", "b\n".into(), Some("a\n".into()))
        .await?;
    assert_eq!(fs::read_to_string(&path)?, "b\r\n");
    Ok(())
}

#[tokio::test]
async fn restored_shell_is_read_only_and_live_sessions_follow_the_actual_host() -> TestResult {
    let dir = Workspace::new()?;
    let a = dir.open()?;
    let wid = Uuid::new_v4();
    let shell = Widget {
        id: wid,
        x: 0,
        y: 0,
        width: 640,
        height: 300,
        z_index: 1,
        updated_ts: 120,
        updated_by: "host".into(),
        kind: WidgetKind::Shell {
            owner_name: "Alice".into(),
            owner_node_id: "host".into(),
            title: "Alice".into(),
            screen_lines: vec!["result".into()],
        },
        comments: vec![],
    };
    a.commit(
        SyncOp::UpsertWidget {
            widget: shell.clone(),
        },
        false,
        None,
    )
    .await?;
    a.save_room_now().await?;
    let b = dir.open()?;
    b.set_user_name("Alice".into()).await?;
    assert!(b.write_pty_input(wid, b"x", None).await.is_err());
    assert_eq!(b.full_state().await.widgets, vec![shell]);
    assert!(b.session_id(wid).is_none());
    b.remote_status(wid, "other", "wrong".into(), true).await;
    assert!(b.session_id(wid).is_none());
    b.remote_status(wid, "host", "session".into(), true).await;
    b.remote_bytes(wid, "host", "session", b"log", true);
    b.remote_bytes(wid, "host", "session", b"log", true);
    b.remote_bytes(wid, "host", "stale", b"wrong", false);
    assert_eq!(b.pty_raw_history_b64(wid), Some(encode_base64(b"log")));
    assert!(b.write_pty_input(wid, b"x", Some("stale")).await.is_err());
    let mut events = b.subscribe();
    b.handle_net_event(NetEvent::PeerDisconnected {
        node_id: "host".into(),
    })
    .await;
    let status = serde_json::to_value(events.try_recv()?)?;
    assert_eq!(status["type"], "shell_status");
    assert_eq!(status["state"], "offline");
    assert_eq!(status["host"], "Alice");
    assert_eq!(status["widget_id"], wid.to_string());
    assert!(status["session_id"].is_null());
    assert!(b
        .write_pty_input(wid, b"ignored", Some("session"))
        .await
        .is_err());
    assert_eq!(
        serde_json::to_value(b.full_state().await.shell_sessions[&wid].clone())?["state"],
        "offline"
    );
    assert!(b.session_id(wid).is_none());
    assert!(b.pty_raw_history_b64(wid).is_none());
    for (node, expected) in [("other", "offline"), ("host", "snapshot")] {
        b.handle_net_event(NetEvent::PeerConnected {
            node_id: node.into(),
            user_name: "Alice".into(),
        })
        .await;
        assert_eq!(
            serde_json::to_value(b.full_state().await.shell_sessions[&wid].clone())?["state"],
            expected
        );
        assert!(b.write_pty_input(wid, b"x", Some("session")).await.is_err());
    }
    b.remote_status(wid, "host", "session".into(), true).await;
    assert_eq!(b.session_id(wid).as_deref(), Some("session"));
    b.remote_bytes(wid, "host", "session", b"old", true);
    b.remote_status(wid, "host", "new".into(), true).await;
    assert!(b.pty_raw_history_b64(wid).is_none());
    b.remote_status(wid, "host", "session".into(), false).await;
    assert_eq!(b.session_id(wid).as_deref(), Some("new"));
    b.remote_status(wid, "host", "new".into(), false).await;
    assert_eq!(
        serde_json::to_value(b.full_state().await.shell_sessions[&wid].clone())?["state"],
        "exited"
    );
    Ok(())
}

#[tokio::test]
async fn natural_exit_keeps_screen_and_remote_delete_releases_pty() -> TestResult {
    let dir = Workspace::new()?;
    let a = dir.open()?;
    let w = a
        .spawn_pty(None, "shell".into(), 0, 0, 640, 400, 24, 80)
        .await?;
    let session = a.session_id(w.id).ok_or("missing live session")?;
    a.write_pty_input(w.id, b"echo terminal_checkpoint\r", Some(&session))
        .await?;
    timeout(Duration::from_secs(10),async{
        while !matches!(&a.state.read().await.widgets[&w.id].kind,WidgetKind::Shell{screen_lines,..} if screen_lines.iter().any(|line|line.contains("terminal_checkpoint"))){
            sleep(Duration::from_millis(25)).await;
        }
    }).await?;
    assert!(a.dirty.load(Ordering::Acquire));
    a.write_pty_input(w.id, b"exit\r", Some(&session)).await?;
    timeout(Duration::from_secs(10), async {
        while !a.exited.lock().is_ok_and(|ids| ids.contains(&w.id)) {
            sleep(Duration::from_millis(25)).await;
        }
    })
    .await?;
    assert!(a.session_id(w.id).is_none());
    assert!(a.state.read().await.widgets.contains_key(&w.id));
    let live = a
        .spawn_pty(None, "second".into(), 0, 0, 640, 400, 24, 80)
        .await?;
    a.commit(
        SyncOp::DeleteWidget {
            id: live.id,
            lamport_ts: 9999,
            node_id: "other".into(),
        },
        false,
        None,
    )
    .await?;
    assert!(a.ptys.lock().is_ok_and(|p| p.is_empty()));
    assert!(a.session_id(live.id).is_none());
    a.save_room_now().await?;
    let reopened = dir.open()?;
    assert!(reopened.exited.lock().is_ok_and(|ids| ids.contains(&w.id)));
    Ok(())
}
