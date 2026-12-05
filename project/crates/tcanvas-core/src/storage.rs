use crate::error::{CoreError, CoreResult};
use crate::model::{Canvas, PixelCell, RoomState, Widget};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Format identifier stored in `.tcanvas` files.
pub const TCANVAS_VERSION: &str = "tcanvas/2";

/// Serializable sparse pixel entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PixelEntry {
    /// World X coordinate.
    pub x: i64,
    /// World Y coordinate.
    pub y: i64,
    /// Pixel cell state.
    pub cell: PixelCell,
}

/// On-disk `.tcanvas` document representation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomDocument {
    /// Format version string (`"tcanvas/2"`).
    pub version: String,
    /// Room name.
    pub room_name: String,
    /// Sparse painted/erased pixel entries.
    pub pixels: Vec<PixelEntry>,
    /// Floating widgets.
    pub widgets: Vec<Widget>,
    /// Deleted widget tombstones `(widget_id, lamport_ts, node_id)`.
    pub deleted_widgets: Vec<(Uuid, u64, String)>,
}

impl RoomDocument {
    /// Convert an in-memory [`RoomState`] into a serializable [`RoomDocument`].
    #[must_use]
    pub fn from_state(state: &RoomState) -> Self {
        let mut pixels: Vec<PixelEntry> = state
            .canvas
            .pixels
            .iter()
            .map(|(&(x, y), cell)| PixelEntry {
                x,
                y,
                cell: cell.clone(),
            })
            .collect();
        pixels.sort_by_key(|p| (p.x, p.y));

        let mut widgets: Vec<Widget> = state.widgets.values().cloned().collect();
        widgets.sort_by_key(|w| (w.z_index, w.id));

        let mut deleted_widgets: Vec<(Uuid, u64, String)> = state
            .deleted_widgets
            .iter()
            .map(|(&id, (ts, node))| (id, *ts, node.clone()))
            .collect();
        deleted_widgets.sort_by_key(|d| d.0);

        Self {
            version: String::from(TCANVAS_VERSION),
            room_name: state.room_name.clone(),
            pixels,
            widgets,
            deleted_widgets,
        }
    }

    /// Reconstruct an in-memory [`RoomState`] from this [`RoomDocument`].
    #[must_use]
    pub fn into_state(self) -> RoomState {
        let mut canvas = Canvas::new();
        for entry in self.pixels {
            canvas.pixels.insert((entry.x, entry.y), entry.cell);
        }
        let mut widgets = HashMap::with_capacity(self.widgets.len());
        for w in self.widgets {
            widgets.insert(w.id, w);
        }
        let mut deleted_widgets = HashMap::with_capacity(self.deleted_widgets.len());
        for (id, ts, node) in self.deleted_widgets {
            deleted_widgets.insert(id, (ts, node));
        }
        RoomState {
            room_name: self.room_name,
            canvas,
            widgets,
            deleted_widgets,
        }
    }
}

/// Compute the default `.tcanvas` file path for a room token (`./room_<prefix>.tcanvas`).
#[must_use]
pub fn default_room_file(token: &str) -> PathBuf {
    let sanitized: String = token
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(8)
        .collect();
    let prefix = if sanitized.is_empty() {
        "default"
    } else {
        sanitized.as_str()
    };
    PathBuf::from(format!("room_{prefix}.tcanvas"))
}

/// Atomically persist `state` to `path` by writing to `<path>.tmp` and renaming.
pub fn save_atomic(path: &Path, state: &RoomState) -> CoreResult<()> {
    let doc = RoomDocument::from_state(state);
    let json = serde_json::to_string_pretty(&doc)?;

    let tmp_name = match path.file_name().and_then(|n| n.to_str()) {
        Some(name) => format!("{name}.tmp"),
        None => String::from("tcanvas.tmp"),
    };
    let tmp_path = path.with_file_name(tmp_name);

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    fs::write(&tmp_path, json)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}

/// Load and validate a `.tcanvas` document from `path`.
pub fn load_state(path: &Path) -> CoreResult<RoomState> {
    let raw = fs::read_to_string(path)?;
    let doc: RoomDocument = serde_json::from_str(&raw)?;
    if doc.version != TCANVAS_VERSION {
        return Err(CoreError::InvalidFormat(format!(
            "expected version '{TCANVAS_VERSION}', found '{}'",
            doc.version
        )));
    }
    Ok(doc.into_state())
}
