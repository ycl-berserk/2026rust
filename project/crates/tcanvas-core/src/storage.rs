use crate::error::{CoreError, CoreResult};
use crate::model::{Canvas, PixelCell, RoomState, VectorStroke, Widget, WidgetVersions};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::Write;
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
    /// HD vector ink strokes drawn on Web clients.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strokes: Vec<VectorStroke>,
    /// Deleted vector stroke tombstones `(stroke_id, lamport_ts, node_id)`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deleted_strokes: Vec<(Uuid, u64, String)>,
    /// Floating widgets.
    pub widgets: Vec<Widget>,
    /// Optional for documents written before partial operations had separate clocks.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub widget_versions: BTreeMap<Uuid, WidgetVersions>,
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

        let strokes: Vec<VectorStroke> =
            state.canvas.sorted_strokes().into_iter().cloned().collect();

        let mut deleted_strokes: Vec<(Uuid, u64, String)> = state
            .canvas
            .deleted_strokes
            .iter()
            .map(|(&id, (ts, node))| (id, *ts, node.clone()))
            .collect();
        deleted_strokes.sort_by_key(|d| d.0);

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
            strokes,
            deleted_strokes,
            widgets,
            widget_versions: state.widget_versions.clone(),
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
        for stroke in self.strokes {
            canvas.strokes.insert(stroke.id, stroke);
        }
        for (id, ts, node) in self.deleted_strokes {
            canvas.deleted_strokes.insert(id, (ts, node));
        }
        canvas
            .deleted_strokes
            .retain(|id, _| !canvas.strokes.contains_key(id));
        let mut widgets = HashMap::with_capacity(self.widgets.len());
        for w in self.widgets {
            widgets.insert(w.id, w);
        }
        let mut deleted_widgets = HashMap::with_capacity(self.deleted_widgets.len());
        for (id, ts, node) in self.deleted_widgets {
            deleted_widgets.insert(id, (ts, node));
        }
        // Older clients sometimes left stale tombstones next to a newer live widget.
        deleted_widgets.retain(|id, _| !widgets.contains_key(id));
        RoomState {
            room_name: self.room_name,
            canvas,
            widgets,
            widget_versions: self.widget_versions,
            deleted_widgets,
        }
    }
}

/// Use the entire UTF-8 token. Truncated and filtered prefixes can alias other rooms.
#[must_use]
pub fn default_room_file(token: &str) -> PathBuf {
    PathBuf::from(format!(
        "room_{:x}.tcanvas",
        Sha256::digest(token.as_bytes())
    ))
}

fn legacy_room_file(token: &str) -> PathBuf {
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

/// Open a matching room. Copy a matching legacy default once without modifying
/// the old file, since its short name may also be used by a different room.
pub fn open_room(
    workspace: &Path,
    token: &str,
    explicit: Option<PathBuf>,
) -> CoreResult<(PathBuf, RoomState)> {
    let use_default = explicit.is_none();
    let path = explicit.unwrap_or_else(|| workspace.join(default_room_file(token)));
    if path.try_exists()? {
        let state = load_state(&path)?;
        if state.room_name != token {
            return Err(CoreError::InvalidFormat(format!(
                "{} belongs to a different room. Use a separate --file path.",
                path.display()
            )));
        }
        return Ok((path, state));
    }
    if use_default {
        let legacy = workspace.join(legacy_room_file(token));
        if legacy.try_exists()? {
            let state = load_state(&legacy)?;
            if state.room_name == token {
                save_atomic(&path, &state)?;
                return Ok((path, state));
            }
        }
    }
    Ok((path, RoomState::new(token)))
}

/// Stage in the destination directory so a rename cannot cross filesystems.
/// Unique names isolate overlapping writers and abandoned temporary files.
fn replace_atomic(
    path: &Path,
    write: impl FnOnce(&mut fs::File) -> CoreResult<()>,
) -> CoreResult<()> {
    let tmp = path.with_file_name(format!(".{}.tcanvas.tmp", Uuid::new_v4()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)?;
    let result = (|| {
        write(&mut file)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

/// Preserve one complete previous revision before atomically replacing the snapshot.
pub fn save_atomic(path: &Path, state: &RoomState) -> CoreResult<()> {
    let json = serde_json::to_vec_pretty(&RoomDocument::from_state(state))?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    if path.try_exists()? {
        let previous = fs::read(path)?;
        // An explicit save immediately after autosave must not erase the last distinct revision.
        if previous == json {
            return Ok(());
        }
        let backup = if path.extension().is_some_and(|ext| ext == "tcanvas") {
            path.with_extension("previous.tcanvas")
        } else {
            let mut name = path.as_os_str().to_owned();
            name.push(".previous.tcanvas");
            PathBuf::from(name)
        };
        replace_atomic(&backup, |file| {
            file.write_all(&previous)?;
            Ok(())
        })?;
    }
    replace_atomic(path, |file| {
        file.write_all(&json)?;
        Ok(())
    })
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
