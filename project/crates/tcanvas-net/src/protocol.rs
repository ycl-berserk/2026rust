use crate::error::{NetError, NetResult};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tcanvas_core::{RoomDocument, SyncOp};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use uuid::Uuid;

/// Maximum wire frame size (16 MiB).
pub const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;

/// Compute the SHA-256 digest of a room `--token`.
#[must_use]
pub fn hash_token(token: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"tcanvas-room:");
    hasher.update(token.as_bytes());
    hasher.finalize().into()
}

/// UDP LAN discovery beacon broadcast every 2 seconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryBeacon {
    /// Peer's unique node ID.
    pub node_id: String,
    /// Display name of the peer.
    pub user_name: String,
    /// SHA-256 hash of the shared room token.
    pub token_hash: [u8; 32],
    /// TCP listening port of the peer.
    pub tcp_port: u16,
}

/// Length-prefixed wire messages exchanged over TCP or in-memory duplex streams.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WireMessage {
    /// Initial token-authenticated handshake.
    Handshake {
        /// Sender node ID.
        node_id: String,
        /// Sender display name.
        user_name: String,
        /// SHA-256 hash of the room token.
        token_hash: [u8; 32],
    },
    /// Full room snapshot sent upon initial peer join.
    FullStateSnapshot {
        /// Sender node ID.
        from_node_id: String,
        /// Complete serialized room document.
        state: RoomDocument,
    },
    /// Incremental CRDT operation.
    SyncOp {
        /// Sender node ID.
        from_node_id: String,
        /// CRDT operation payload.
        op: SyncOp,
    },
    /// Guest request to spawn a shared shell on the room host.
    ShellPermissionRequest {
        /// Requesting guest node ID.
        requester_id: String,
        /// Requesting guest display name.
        requester_name: String,
        /// Proposed shell widget ID.
        widget_id: Uuid,
    },
    /// Host response to a [`WireMessage::ShellPermissionRequest`].
    ShellPermissionDecision {
        /// Target shell widget ID.
        widget_id: Uuid,
        /// Whether the host approved spawning the shell.
        allowed: bool,
        /// Host node ID.
        host_node_id: String,
        /// Host display name.
        host_name: String,
    },
    /// Keystrokes forwarded from a guest to a host-owned shared shell.
    RemoteShellInput {
        /// Target shell widget ID.
        widget_id: Uuid,
        /// Raw terminal input bytes.
        bytes: Vec<u8>,
    },
    /// Raw ANSI/VT100 output bytes streamed from a shell host to peers for full-color rendering.
    RemoteShellRaw {
        /// Target shell widget ID.
        widget_id: Uuid,
        /// Raw PTY output bytes preserving ANSI / TrueColor escape sequences.
        bytes: Vec<u8>,
    },
    /// Ephemeral collaborator cursor, camera viewport, and widget scroll position.
    ViewportPresence {
        /// Collaborator node ID.
        node_id: String,
        /// Collaborator display name.
        user_name: String,
        /// Assigned hex accent color.
        color: String,
        /// World X cursor coordinate.
        world_x: i64,
        /// World Y cursor coordinate.
        world_y: i64,
        /// Camera viewport center world X (used by `Follow` mode).
        #[serde(default)]
        view_cx: i64,
        /// Camera viewport center world Y (used by `Follow` mode).
        #[serde(default)]
        view_cy: i64,
        /// Camera zoom in permille (`1000` = 100%, used by `Follow` mode).
        #[serde(default)]
        view_zoom_permille: u16,
        /// Active widget ID, if any.
        active_widget_id: Option<Uuid>,
        /// Normalized scroll ratio in `0..=10000`.
        scroll_permille: u16,
        /// Top visible line (1-based).
        top_line: u32,
        /// Short scrollbar indicator label (e.g. `Bob · L42`).
        label: String,
    },
    /// Toggle room-wide synchronized scrolling for a specific widget (`Sync` pill).
    WidgetSyncMode {
        /// Target widget UUID.
        widget_id: Uuid,
        /// Whether synchronized scrolling is enabled.
        enabled: bool,
        /// Display name of the user who toggled it.
        by_name: String,
    },
    /// Room-wide P2P text chat message exchanged over LAN.
    ChatMessage {
        /// Stable message UUID.
        id: Uuid,
        /// Sender node ID.
        sender_id: String,
        /// Sender display name.
        sender_name: String,
        /// Sender accent color.
        sender_color: String,
        /// Plain text message body.
        body: String,
        /// Epoch milliseconds.
        sent_at_ms: u64,
    },
    /// Keepalive heartbeat.
    Heartbeat {
        /// Sender node ID.
        node_id: String,
        /// Monotonic sequence number.
        seq: u64,
    },
}

/// Encode and write one length-prefixed [`WireMessage`] to `writer`.
pub async fn write_frame<W: AsyncWrite + Unpin>(
    writer: &mut W,
    msg: &WireMessage,
) -> NetResult<()> {
    let payload =
        serde_json::to_vec(msg).map_err(|e| NetError::Codec(format!("encode json: {e}")))?;
    if payload.len() > MAX_FRAME_BYTES {
        return Err(NetError::Codec(format!(
            "frame size {} exceeds max {MAX_FRAME_BYTES}",
            payload.len()
        )));
    }
    let len = u32::try_from(payload.len())
        .map_err(|_| NetError::Codec(String::from("frame length overflow")))?;
    writer.write_all(&len.to_be_bytes()).await?;
    writer.write_all(&payload).await?;
    writer.flush().await?;
    Ok(())
}

/// Read and decode one length-prefixed [`WireMessage`] from `reader`.
///
/// Returns `Ok(None)` on clean EOF before the next frame header.
pub async fn read_frame<R: AsyncRead + Unpin>(reader: &mut R) -> NetResult<Option<WireMessage>> {
    let mut len_buf = [0u8; 4];
    match reader.read_exact(&mut len_buf).await {
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(err) => return Err(NetError::Io(err)),
    }
    let frame_len = u32::from_be_bytes(len_buf) as usize;
    if frame_len > MAX_FRAME_BYTES {
        return Err(NetError::Codec(format!(
            "incoming frame {frame_len} exceeds max {MAX_FRAME_BYTES}"
        )));
    }
    let mut payload = vec![0u8; frame_len];
    reader.read_exact(&mut payload).await?;
    let msg = serde_json::from_slice::<WireMessage>(&payload)
        .map_err(|e| NetError::Codec(format!("decode json: {e}")))?;
    Ok(Some(msg))
}
