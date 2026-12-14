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
    let (x, y) = tokio::io::duplex(4096);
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

struct Workspace(PathBuf);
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
    let id = note.id;
    let next = edit(&b, Some(id), "b", Some("a")).await?;
    assert!(next.updated_ts > 100);
    assert!(matches!(events.try_recv(),Ok(BackendEvent::WidgetUpsert{widget}) if widget==next));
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
    b.disconnect_sessions("host").await;
    assert!(b.session_id(wid).is_none());
    assert!(b.pty_raw_history_b64(wid).is_none());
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
