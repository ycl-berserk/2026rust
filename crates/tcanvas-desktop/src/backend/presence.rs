use super::*;
use tokio::time::{Instant, MissedTickBehavior};

// The browser answers a named SSE event. Three missed heartbeats plus a
// scheduling margin give a 3.5–3.75s cutoff independent of room persistence.
pub(crate) const PRESENCE_PING_INTERVAL: Duration = Duration::from_secs(1);
const BROWSER_TIMEOUT: Duration = Duration::from_millis(3500);
const EXPIRY_INTERVAL: Duration = Duration::from_millis(250);
const LEGACY_TIMEOUT: Duration = Duration::from_secs(35);
const REBROADCAST_INTERVAL: Duration = Duration::from_secs(10);

#[derive(Default)]
pub(super) struct PresenceState {
    // Tabs share a guest ID (or the bridge's node ID), but never an SSE session.
    sessions: HashMap<Uuid, Option<BrowserSession>>,
    active: HashMap<String, ActivePresence>,
}

struct BrowserSession {
    node_id: String,
    last_seq: u64,
    expires_at: Instant,
}

struct ActivePresence {
    owner: String,
    session_id: Option<Uuid>,
    seen: Instant,
    payload: PeerPresencePayload,
}

impl PresenceState {
    pub(super) fn accept(
        &mut self,
        id: Uuid,
        presence: &PeerPresencePayload,
        seq: Option<u64>,
        idle: bool,
        fast_heartbeat: bool,
    ) -> bool {
        let now = Instant::now();
        let Some(bound) = self.sessions.get_mut(&id) else {
            return false;
        };
        let tab = bound.get_or_insert_with(|| BrowserSession {
            node_id: presence.node_id.clone(),
            last_seq: 0,
            expires_at: now,
        });
        if tab.node_id != presence.node_id {
            return false;
        }
        // Pointer POSTs use separate connections and may arrive out of order.
        if let Some(seq) = seq {
            if seq <= tab.last_seq {
                return false;
            }
            tab.last_seq = seq;
        }
        tab.expires_at = now
            + if fast_heartbeat {
                BROWSER_TIMEOUT
            } else {
                LEGACY_TIMEOUT
            };
        let Some(current) = self.active.get(&presence.node_id).filter(|_| idle) else {
            return true;
        };
        // Quiet tabs prove their own liveness without stealing the active
        // tab's position. They may take over after a silent disconnection.
        if current.session_id != Some(id) {
            return current
                .session_id
                .and_then(|key| self.sessions.get(&key)?.as_ref())
                .is_none_or(|other| other.expires_at <= now);
        }
        // Renew locally without triggering React updates on every connected
        // client. Periodically republish to late joiners and older LAN peers.
        current.payload != *presence || current.seen.elapsed() >= REBROADCAST_INTERVAL
    }
}

impl WorkspaceBackend {
    pub(crate) async fn open_presence_session(&self) -> (Uuid, BackendEvent) {
        let session_id = Uuid::new_v4();
        self.presences
            .write()
            .await
            .sessions
            .insert(session_id, None);
        let event = BackendEvent::PresenceSession {
            session_id,
            node_id: self.node_id.clone(),
            peers: self.connected_peers().await,
            presences: self.current_presences().await,
        };
        (session_id, event)
    }

    pub(crate) async fn close_presence_session(&self, id: Uuid) {
        let mut state = self.presences.write().await;
        let Some(Some(BrowserSession { node_id, .. })) = state.sessions.remove(&id) else {
            return;
        };
        if state
            .sessions
            .values()
            .flatten()
            .any(|other| other.node_id == node_id && other.expires_at > Instant::now())
        {
            return;
        }
        if state
            .active
            .get(&node_id)
            .is_some_and(|p| p.owner == self.node_id)
        {
            state.active.remove(&node_id);
            self.announce_departure(node_id).await;
        }
    }

    async fn announce_departure(&self, node_id: String) {
        let _ = self.events_tx.send(BackendEvent::PeerDisconnected {
            node_id: node_id.clone(),
        });
        self.peers
            .broadcast(WireMessage::PresenceLeft { node_id })
            .await;
    }

    pub(super) async fn current_presences(&self) -> Vec<PeerPresencePayload> {
        self.presences
            .read()
            .await
            .active
            .values()
            .map(|p| p.payload.clone())
            .collect()
    }

    pub(super) async fn rename_presence(&self, node_id: &str, name: &str) {
        if let Some(p) = self.presences.write().await.active.get_mut(node_id) {
            p.payload.user_name = name.to_owned();
        }
    }

    pub(super) fn publish_presence(
        &self,
        state: &mut PresenceState,
        owner: &str,
        session_id: Option<Uuid>,
        presence: PeerPresencePayload,
    ) {
        state.active.insert(
            presence.node_id.clone(),
            ActivePresence {
                owner: owner.to_owned(),
                session_id,
                seen: Instant::now(),
                payload: presence.clone(),
            },
        );
        let _ = self
            .events_tx
            .send(BackendEvent::ViewportPresence { presence });
    }

    pub(super) async fn receive_presence(&self, owner: &str, presence: PeerPresencePayload) {
        if presence.node_id != owner && !presence.node_id.starts_with("web:") {
            return;
        }
        let mut state = self.presences.write().await;
        self.publish_presence(&mut state, owner, None, presence);
    }

    pub(super) async fn remove_remote_presences(&self, owner: &str, participant: Option<&str>) {
        // A lost P2P socket takes every browser on that bridge with it. A
        // single browser departure must never remove another bridge's cursor.
        self.presences.write().await.active.retain(|id, p| {
            if p.owner != owner || participant.is_some_and(|target| target != id) {
                return true;
            }
            // The caller already emits the P2P node's own disconnect on socket loss.
            if participant.is_some() || id != owner {
                let _ = self.events_tx.send(BackendEvent::PeerDisconnected {
                    node_id: id.clone(),
                });
            }
            false
        });
    }

    pub(super) fn start_presence_expiry(self: &Arc<Self>) {
        let weak = Arc::downgrade(self);
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(EXPIRY_INTERVAL);
            ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);
            loop {
                ticker.tick().await;
                let Some(backend) = weak.upgrade() else { break };
                backend.expire_stream_tickets();
                backend.expire_presences().await;
            }
        });
    }

    async fn expire_presences(&self) {
        let mut state = self.presences.write().await;
        let PresenceState { sessions, active } = &mut *state;
        if active.is_empty() {
            return;
        }
        let now = Instant::now();
        let live: HashSet<_> = sessions
            .values()
            .flatten()
            .filter(|tab| tab.expires_at > now)
            .map(|tab| tab.node_id.as_str())
            .collect();
        let mut expired = Vec::new();
        active.retain(|id, p| {
            // Only the originating bridge sees browser heartbeats. Other
            // bridges rely on PresenceLeft and retain the legacy fallback.
            if p.owner == self.node_id && p.session_id.is_some() {
                if live.contains(id.as_str()) {
                    return true;
                }
            } else if p.seen.elapsed() < LEGACY_TIMEOUT {
                return true;
            }
            if p.owner == self.node_id {
                expired.push(id.clone());
            } else if id.starts_with("web:") {
                let _ = self.events_tx.send(BackendEvent::PeerDisconnected {
                    node_id: id.clone(),
                });
            } else {
                // Older LAN peers send their own cursor only on mouse movement.
                return true;
            }
            false
        });
        for node_id in expired {
            self.announce_departure(node_id).await;
        }
    }
}
