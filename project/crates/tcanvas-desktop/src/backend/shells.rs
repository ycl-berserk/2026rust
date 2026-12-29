use super::*;

#[derive(Clone)]
pub(super) struct Session {
    host_id: String,
    id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShellStatus {
    state: String,
    session_id: Option<String>,
    host: String,
}

impl WorkspaceBackend {
    pub fn session_id(&self, id: Uuid) -> Option<String> {
        self.session(id).map(|s| s.id)
    }
    fn session(&self, id: Uuid) -> Option<Session> {
        self.sessions.lock().ok()?.get(&id).cloned()
    }
    pub(super) fn match_session(&self, id: Uuid, host: &str, session: &str) -> bool {
        self.session(id)
            .is_some_and(|s| s.host_id == host && s.id == session)
    }
    pub(super) async fn owned_by(&self, id: Uuid, host: &str) -> bool {
        matches!(self.state.read().await.widgets.get(&id).map(|w|&w.kind),Some(WidgetKind::Shell{owner_node_id,..}) if owner_node_id==host)
    }
    fn shell_status(&self, w: &Widget) -> Option<ShellStatus> {
        let WidgetKind::Shell {
            owner_node_id,
            owner_name,
            ..
        } = &w.kind
        else {
            return None;
        };
        let live = self.session(w.id).filter(|s| s.host_id == *owner_node_id);
        let state = if live.is_some() {
            "running"
        } else if self.exited.lock().ok()?.contains(&w.id) {
            "exited"
        } else if self.disconnected.lock().ok()?.contains(&w.id) {
            "offline"
        } else {
            "snapshot"
        };
        Some(ShellStatus {
            state: state.into(),
            session_id: live.map(|s| s.id),
            host: owner_name.clone(),
        })
    }
    pub(super) fn shell_statuses(&self, widgets: &[Widget]) -> HashMap<Uuid, ShellStatus> {
        widgets
            .iter()
            .filter_map(|w| Some((w.id, self.shell_status(w)?)))
            .collect()
    }
    pub(super) fn publish_shell_status(&self, w: &Widget) {
        if let Some(status) = self.shell_status(w) {
            let _ = self.events_tx.send(BackendEvent::ShellStatus {
                widget_id: w.id,
                status,
            });
        }
    }

    pub(super) async fn send_sessions(&self, target: &str) {
        let sessions: Vec<_> = self
            .sessions
            .lock()
            .map(|map| {
                map.iter()
                    .filter(|(_, s)| s.host_id == self.node_id)
                    .map(|(id, s)| (*id, s.id.clone()))
                    .collect()
            })
            .unwrap_or_default();
        for (widget_id, session_id) in sessions {
            let history = self
                .ptys
                .lock()
                .ok()
                .and_then(|map| map.get(&widget_id).cloned())
                .and_then(|pty| Some(pty.lock().ok()?.raw_history_bytes()));
            if let Some(bytes) = history {
                self.peers
                    .send_to(
                        target,
                        WireMessage::ShellSession {
                            widget_id,
                            session_id: session_id.clone(),
                            active: true,
                        },
                    )
                    .await;
                self.peers
                    .send_to(
                        target,
                        WireMessage::RemoteShellRawV2 {
                            widget_id,
                            session_id,
                            bytes,
                            history: true,
                        },
                    )
                    .await;
            }
        }
    }

    pub(super) async fn remote_status(
        &self,
        id: Uuid,
        host: &str,
        session_id: String,
        active: bool,
    ) {
        let state = self.state.read().await;
        let Some(widget) = state.widgets.get(&id) else {
            return;
        };
        if !matches!(&widget.kind,WidgetKind::Shell{owner_node_id,..} if owner_node_id==host) {
            return;
        }
        if active {
            if !self.match_session(id, host, &session_id) {
                if let Ok(mut buffers) = self.remote_pty_raw.lock() {
                    buffers.remove(&id);
                }
            }
            if let Ok(mut live) = self.sessions.lock() {
                live.insert(
                    id,
                    Session {
                        host_id: host.into(),
                        id: session_id,
                    },
                );
            }
            if let Ok(mut ids) = self.disconnected.lock() {
                ids.remove(&id);
            }
            if let Ok(mut ids) = self.exited.lock() {
                ids.remove(&id);
            }
        } else if self.match_session(id, host, &session_id) {
            if let Ok(mut live) = self.sessions.lock() {
                live.remove(&id);
            }
            if let Ok(mut buffers) = self.remote_pty_raw.lock() {
                buffers.remove(&id);
            }
            if let Ok(mut ids) = self.exited.lock() {
                ids.insert(id);
            }
            self.mark_dirty();
        } else {
            return;
        }
        self.publish_shell_status(widget);
    }

    // A host only re-announces live sessions. Processes which ended during the
    // outage stay read-only snapshots until we have an explicit status.
    pub(super) async fn reconnect_sessions(&self, host: &str) {
        let state = self.state.read().await;
        let mut restored = Vec::new();
        if let Ok(mut offline) = self.disconnected.lock() {
            offline.retain(|id| {
                let Some(widget) = state.widgets.get(id) else { return false };
                if matches!(&widget.kind, WidgetKind::Shell {owner_node_id, ..} if owner_node_id == host) {
                    restored.push(widget);
                    return false;
                }
                true
            });
        }
        for widget in restored {
            self.publish_shell_status(widget);
        }
    }

    pub(super) async fn disconnect_sessions(&self, host: &str) {
        let state = self.state.read().await;
        let removed: Vec<_> = self
            .sessions
            .lock()
            .map(|mut live| {
                let mut ids = Vec::new();
                live.retain(|id, session| {
                    if session.host_id != host {
                        return true;
                    }
                    ids.push(*id);
                    false
                });
                ids
            })
            .unwrap_or_default();
        for id in removed {
            if let Ok(mut ids) = self.disconnected.lock() {
                ids.insert(id);
            }
            if let Ok(mut buffers) = self.remote_pty_raw.lock() {
                buffers.remove(&id);
            }
            if let Some(w) = state.widgets.get(&id) {
                self.publish_shell_status(w);
            }
        }
    }

    pub(super) fn remote_bytes(
        &self,
        widget_id: Uuid,
        host: &str,
        session_id: &str,
        bytes: &[u8],
        history: bool,
    ) {
        if !self.match_session(widget_id, host, session_id) {
            return;
        }
        if let Ok(mut guard) = self.remote_pty_raw.lock() {
            let buf = guard.entry(widget_id).or_default();
            if history {
                *buf = tcanvas_pty::RawHistory::default();
            }
            buf.append(bytes);
        }
        let _ = self.events_tx.send(BackendEvent::PtyRaw {
            widget_id: widget_id.to_string(),
            session_id: session_id.into(),
            history,
            data_b64: encode_base64(bytes),
        });
    }

    pub(super) fn remove_session(&self, id: Uuid) {
        if let Ok(mut live) = self.sessions.lock() {
            live.remove(&id);
        }
        if let Ok(mut ids) = self.exited.lock() {
            ids.remove(&id);
        }
        if let Ok(mut ids) = self.disconnected.lock() {
            ids.remove(&id);
        }
        if let Ok(mut buffers) = self.remote_pty_raw.lock() {
            buffers.remove(&id);
        }
        if let Some(pty) = self.ptys.lock().ok().and_then(|mut p| p.remove(&id)) {
            if let Ok(mut p) = pty.lock() {
                let _ = p.kill();
            }
        }
    }

    /// Spawn a real local interactive PTY shell and stream coalesced diffs to SSE + LAN peers.
    #[allow(clippy::too_many_arguments)]
    pub async fn spawn_pty(
        self: &Arc<Self>,
        requested_id: Option<Uuid>,
        title: String,
        x: i64,
        y: i64,
        width: u16,
        height: u16,
        rows: u16,
        cols: u16,
    ) -> Result<Widget, BackendError> {
        let widget_id = requested_id.unwrap_or_else(Uuid::new_v4);
        let already_used = {
            let state = self.state.read().await;
            state.widgets.contains_key(&widget_id) || state.deleted_widgets.contains_key(&widget_id)
        };
        if already_used {
            return Err(BackendError::Conflict(
                "a new shell requires a fresh window".into(),
            ));
        }
        let session_id = Uuid::new_v4().to_string();
        // Isolate integration tests from a user's interactive startup scripts.
        #[cfg(all(test, unix))]
        let (pty, notify_rx) =
            PtyTerminal::spawn_with_shell(rows, cols, &self.workspace_dir, "/bin/sh")?;
        #[cfg(all(test, windows))]
        let (pty, notify_rx) =
            PtyTerminal::spawn_with_shell(rows, cols, &self.workspace_dir, "cmd.exe")?;
        #[cfg(not(all(test, any(unix, windows))))]
        let (pty, notify_rx) = PtyTerminal::spawn(rows, cols, &self.workspace_dir)?;
        let initial_lines = trim_trailing_empty(pty.screen_lines());
        let raw_rx = pty.subscribe_raw();
        let pty_arc = Arc::new(Mutex::new(pty));

        {
            let mut guard = self.ptys.lock().map_err(|_| BackendError::Lock)?;
            if guard.contains_key(&widget_id) {
                return Err(BackendError::Conflict("shell already running".into()));
            }
            guard.insert(widget_id, Arc::clone(&pty_arc));
        }

        let ts = self.next_ts()?;
        let widget = Widget {
            id: widget_id,
            x,
            y,
            width: width.max(320),
            height: height.max(200),
            z_index: self.state.read().await.max_z_index().saturating_add(1),
            updated_ts: ts,
            updated_by: self.node_id.clone(),
            kind: WidgetKind::Shell {
                title,
                owner_node_id: self.node_id.clone(),
                owner_name: self.peers.user_name(),
                screen_lines: initial_lines,
            },
            comments: Vec::new(),
        };
        self.sessions
            .lock()
            .map_err(|_| BackendError::Lock)?
            .insert(
                widget_id,
                Session {
                    host_id: self.node_id.clone(),
                    id: session_id.clone(),
                },
            );
        if let Err(e) = self
            .apply_and_broadcast(SyncOp::UpsertWidget {
                widget: widget.clone(),
            })
            .await
        {
            self.remove_session(widget_id);
            return Err(e);
        }
        self.peers
            .broadcast(WireMessage::ShellSession {
                widget_id,
                session_id: session_id.clone(),
                active: true,
            })
            .await;
        self.attach_pty_pumps(widget_id, session_id, pty_arc, raw_rx, notify_rx);
        Ok(widget)
    }

    fn attach_pty_pumps(
        self: &Arc<Self>,
        widget_id: Uuid,
        session_id: String,
        pty_arc: Arc<Mutex<PtyTerminal>>,
        mut raw_rx: broadcast::Receiver<Vec<u8>>,
        mut notify_rx: tokio::sync::mpsc::UnboundedReceiver<()>,
    ) {
        // 1. Stream raw ANSI/TrueColor bytes immediately to local `xterm.js` AND all LAN peers
        let raw_tx_events = self.events_tx.clone();
        let raw_peers = self.peers.clone();
        let wid_str = widget_id.to_string();
        let raw_session = session_id.clone();
        tokio::spawn(async move {
            loop {
                match raw_rx.recv().await {
                    Ok(mut chunk) => {
                        while let Ok(more) = raw_rx.try_recv() {
                            chunk.extend_from_slice(&more);
                            if chunk.len() >= 16 * 1024 {
                                break;
                            }
                        }
                        let _ = raw_tx_events.send(BackendEvent::PtyRaw {
                            widget_id: wid_str.clone(),
                            session_id: raw_session.clone(),
                            history: false,
                            data_b64: encode_base64(&chunk),
                        });
                        raw_peers
                            .broadcast(WireMessage::RemoteShellRawV2 {
                                session_id: raw_session.clone(),
                                history: false,
                                widget_id,
                                bytes: chunk,
                            })
                            .await;
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        });

        // The read thread drops its sole notification sender at EOF.
        let bg = Arc::clone(self);
        tokio::spawn(async move {
            let mut check_exit = tokio::time::interval(Duration::from_millis(300));
            loop {
                tokio::select! {
                    msg=notify_rx.recv()=>if msg.is_none(){break;},
                    _=check_exit.tick()=>{
                        if !bg.match_session(widget_id,&bg.node_id,&session_id)
                            || pty_arc.lock().is_ok_and(|mut p|p.has_exited().unwrap_or(false)){
                            break;
                        }
                        continue;
                    }
                }
                tokio::time::sleep(Duration::from_millis(30)).await;
                while notify_rx.try_recv().is_ok() {}
                if !bg.match_session(widget_id, &bg.node_id, &session_id) {
                    return;
                }
                let Ok(lines) = pty_arc.lock().map(|p| p.changed_screen_lines()) else {
                    break;
                };
                if let Some(lines) = lines {
                    let _ = bg
                        .update_screen(widget_id, trim_trailing_empty(lines))
                        .await;
                }
            }
            let _ = bg.finish_shell(widget_id, false).await;
        });
    }

    async fn update_screen(
        &self,
        widget_id: Uuid,
        screen_lines: Vec<String>,
    ) -> Result<(), BackendError> {
        // Closing or resizing a shell often leaves the visible text identical.
        if matches!(self.state.read().await.widgets.get(&widget_id).map(|w| &w.kind),
            Some(WidgetKind::Shell { screen_lines: prior, .. }) if *prior == screen_lines)
        {
            return Ok(());
        }
        self.apply_and_broadcast(SyncOp::ShellOutputUpdate {
            widget_id,
            screen_lines,
            lamport_ts: self.next_ts()?,
            node_id: self.node_id.clone(),
        })
        .await
    }

    async fn finish_shell(&self, widget_id: Uuid, kill: bool) -> Result<bool, BackendError> {
        let Some(pty) = self
            .ptys
            .lock()
            .map_err(|_| BackendError::Lock)?
            .remove(&widget_id)
        else {
            return Ok(false);
        };
        let Some(session) = self
            .sessions
            .lock()
            .map_err(|_| BackendError::Lock)?
            .remove(&widget_id)
        else {
            return Ok(false);
        };
        let lines = {
            let mut p = pty.lock().map_err(|_| BackendError::Lock)?;
            if kill {
                let _ = p.kill();
            }
            trim_trailing_empty(p.screen_lines())
        };
        let _ = self.update_screen(widget_id, lines).await;
        {
            let state = self.state.read().await;
            let Some(w) = state.widgets.get(&widget_id) else {
                return Ok(true);
            };
            self.exited
                .lock()
                .map_err(|_| BackendError::Lock)?
                .insert(widget_id);
            self.publish_shell_status(w);
            self.mark_dirty();
        }
        self.peers
            .broadcast(WireMessage::ShellSession {
                widget_id,
                session_id: session.id,
                active: false,
            })
            .await;
        Ok(true)
    }

    pub(super) fn write_local_pty_only(
        &self,
        widget_id: Uuid,
        bytes: &[u8],
    ) -> Result<bool, BackendError> {
        let pty_arc = {
            let guard = self.ptys.lock().map_err(|_| BackendError::Lock)?;
            guard.get(&widget_id).cloned()
        };
        if let Some(pty_arc) = pty_arc {
            let mut pty = pty_arc.lock().map_err(|_| BackendError::Lock)?;
            pty.write_bytes(bytes)?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Input is routed only to a live, explicitly announced process.
    pub async fn write_pty_input(
        &self,
        widget_id: Uuid,
        bytes: &[u8],
        expected: Option<&str>,
    ) -> Result<(), BackendError> {
        let Some(session) = self.session(widget_id) else {
            return Err(BackendError::Conflict("read-only terminal history".into()));
        };
        if expected.is_some_and(|s| s != session.id)
            || !self.owned_by(widget_id, &session.host_id).await
        {
            return Err(BackendError::Conflict("terminal session changed".into()));
        }
        if session.host_id == self.node_id {
            if self.write_local_pty_only(widget_id, bytes)? {
                return Ok(());
            }
        } else if self
            .peers
            .try_send_to(
                &session.host_id,
                WireMessage::RemoteShellInputV2 {
                    widget_id,
                    session_id: session.id,
                    bytes: bytes.to_vec(),
                },
            )
            .await
        {
            return Ok(());
        }
        Err(BackendError::Conflict("terminal host is offline".into()))
    }

    /// Resize a running local PTY.
    pub fn resize_pty(&self, widget_id: Uuid, rows: u16, cols: u16) -> Result<(), BackendError> {
        let pty_arc = {
            let guard = self.ptys.lock().map_err(|_| BackendError::Lock)?;
            guard
                .get(&widget_id)
                .cloned()
                .ok_or_else(|| BackendError::NotFound(format!("pty {widget_id}")))?
        };
        let mut pty = pty_arc.lock().map_err(|_| BackendError::Lock)?;
        pty.resize(rows, cols)?;
        Ok(())
    }

    /// End processes but preserve each final screen as a read-only window.
    pub async fn kill_pty(&self, widget_id: Option<Uuid>) -> Result<usize, BackendError> {
        let ids: Vec<Uuid> = match widget_id {
            Some(id) => vec![id],
            None => self
                .ptys
                .lock()
                .map_err(|_| BackendError::Lock)?
                .keys()
                .copied()
                .collect(),
        };
        let mut count = 0;
        for id in ids {
            if self.finish_shell(id, true).await? {
                count += 1;
            }
        }
        Ok(count)
    }
}
