use crate::error::{NetError, NetResult};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tcanvas_core::{RoomDocument, SyncOp};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use uuid::Uuid;

/// Maximum wire frame size (16 MiB).
pub const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;

/// Limit the complete encoded message, including all image and document data.
pub const MAX_MESSAGE_BYTES: usize = 128 * 1024 * 1024;

/// V2 introduced multi-frame messages, terminal sessions and chat history.
/// V3 adds connection-local deltas, explicit presence removal and 1s idle heartbeats.
/// V4 also supports sequential row splices for terminal output.
pub(crate) const PROTOCOL_VERSION: u8 = 4;

// The high bit is always clear in a legacy length prefix. A single writer per
// stream keeps fragments contiguous, so no request IDs or partial room updates
// are needed. Only the final fragment may be shorter than MAX_FRAME_BYTES.
const MORE_FRAMES: u32 = 1 << 31;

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
        /// Missing on peers that predate protocol negotiation.
        #[serde(default)]
        protocol: u8,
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
    /// A host started or ended a particular process in this terminal window.
    ShellSession {
        /// Persistent shell widget ID.
        widget_id: Uuid,
        /// Unique ID for this process lifetime.
        session_id: String,
        /// True until this process exits or is stopped.
        active: bool,
    },
    /// Input intended for one specific live terminal process.
    RemoteShellInputV2 {
        /// Target shell widget ID.
        widget_id: Uuid,
        /// Host process expected to receive these bytes.
        session_id: String,
        /// Raw terminal input bytes.
        bytes: Vec<u8>,
    },
    /// Live or replayed output from one specific host process.
    RemoteShellRawV2 {
        /// Target shell widget ID.
        widget_id: Uuid,
        /// Host process producing these bytes.
        session_id: String,
        /// Raw terminal output.
        bytes: Vec<u8>,
        /// True for a history replay, false for an incremental chunk.
        history: bool,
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
    /// A browser closed its last live event stream on the sending node.
    PresenceLeft {
        /// Sender's node ID or one of its browser guest IDs.
        node_id: String,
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
    /// Previous chat entries supplied on join. Only ChatMessage items are valid.
    ChatHistory {
        /// Historical messages, with their original IDs and timestamps.
        messages: Vec<WireMessage>,
    },
    /// Keepalive heartbeat.
    Heartbeat {
        /// Sender node ID.
        node_id: String,
        /// Monotonic sequence number.
        seq: u64,
        /// Current display name, absent on earlier protocol versions.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        user_name: Option<String>,
    },
}

/// Encode and write a complete [`WireMessage`]. Messages up to 16 MiB retain
/// their original on-wire representation.
pub async fn write_frame<W: AsyncWrite + Unpin>(
    writer: &mut W,
    msg: &WireMessage,
) -> NetResult<()> {
    write_message(writer, msg, MAX_MESSAGE_BYTES).await
}

pub(crate) async fn write_message<W: AsyncWrite + Unpin, M: Serialize>(
    writer: &mut W,
    msg: &M,
    max_bytes: usize,
) -> NetResult<()> {
    let payload =
        serde_json::to_vec(msg).map_err(|e| NetError::Codec(format!("encode json: {e}")))?;
    if payload.len() > max_bytes {
        return Err(NetError::Codec(format!(
            "message length {} exceeds the peer limit of {max_bytes} bytes",
            payload.len()
        )));
    }
    let chunks = payload.chunks(MAX_FRAME_BYTES);
    let count = chunks.len();
    for (index, chunk) in chunks.enumerate() {
        let mut header = chunk.len() as u32;
        if index + 1 < count {
            header |= MORE_FRAMES;
        }
        writer.write_u32(header).await?;
        writer.write_all(chunk).await?;
    }
    writer.flush().await?;
    Ok(())
}

/// Read and decode one complete [`WireMessage`] from `reader`.
///
/// Returns `Ok(None)` on clean EOF before the next frame header.
pub async fn read_frame<R: AsyncRead + Unpin>(reader: &mut R) -> NetResult<Option<WireMessage>> {
    read_payload(reader)
        .await?
        .as_deref()
        .map(decode_message)
        .transpose()
}

pub(crate) async fn read_payload<R: AsyncRead + Unpin>(
    reader: &mut R,
) -> NetResult<Option<Vec<u8>>> {
    let mut header = [0u8; 4];
    // EOF is clean only before the first byte of a new message.
    if reader.read(&mut header[..1]).await? == 0 {
        return Ok(None);
    }
    reader.read_exact(&mut header[1..]).await?;
    let mut payload = Vec::new();
    loop {
        let word = u32::from_be_bytes(header);
        let more = word & MORE_FRAMES != 0;
        let len = (word & !MORE_FRAMES) as usize;
        if len == 0 || len > MAX_FRAME_BYTES || (more && len != MAX_FRAME_BYTES) {
            return Err(NetError::Codec(format!("invalid frame length {len}")));
        }
        let start = payload.len();
        let end = start + len;
        if end > MAX_MESSAGE_BYTES || (more && end == MAX_MESSAGE_BYTES) {
            return Err(NetError::Codec(format!(
                "incoming message exceeds {MAX_MESSAGE_BYTES} bytes"
            )));
        }
        payload.resize(end, 0);
        reader.read_exact(&mut payload[start..]).await?;
        if !more {
            break;
        }
        reader.read_exact(&mut header).await?;
    }
    Ok(Some(payload))
}

pub(crate) fn decode_message(payload: &[u8]) -> NetResult<WireMessage> {
    let msg = serde_json::from_slice::<WireMessage>(payload)
        .map_err(|e| NetError::Codec(format!("decode json: {e}")))?;
    if let WireMessage::ChatHistory { messages } = &msg {
        if !messages
            .iter()
            .all(|m| matches!(m, WireMessage::ChatMessage { .. }))
        {
            return Err(NetError::Codec("invalid chat history entry".into()));
        }
    }
    Ok(msg)
}
