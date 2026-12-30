use crate::error::{CoreError, CoreResult};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use uuid::Uuid;

/// 24-bit RGB color used for half-block canvas pixels and remote cursors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RgbColor {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

impl RgbColor {
    /// Construct an [`RgbColor`].
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Parse a named color (`black`, `red`, `green`, `blue`, `yellow`, `cyan`,
    /// `magenta`, `white`) or `#RRGGBB` hex literal.
    pub fn parse(input: &str) -> CoreResult<Self> {
        let trimmed = input.trim();
        match trimmed.to_ascii_lowercase().as_str() {
            "black" => return Ok(Self::new(20, 20, 24)),
            "red" => return Ok(Self::new(235, 87, 87)),
            "green" => return Ok(Self::new(72, 199, 142)),
            "blue" => return Ok(Self::new(86, 156, 214)),
            "yellow" => return Ok(Self::new(242, 201, 76)),
            "cyan" => return Ok(Self::new(78, 201, 176)),
            "magenta" => return Ok(Self::new(197, 134, 192)),
            "white" => return Ok(Self::new(240, 240, 245)),
            _ => {}
        }

        let hex = trimmed
            .strip_prefix('#')
            .ok_or_else(|| CoreError::InvalidColor(trimmed.to_string()))?;
        if hex.len() != 6 {
            return Err(CoreError::InvalidColor(trimmed.to_string()));
        }
        let r = u8::from_str_radix(&hex[0..2], 16)
            .map_err(|_| CoreError::InvalidColor(trimmed.to_string()))?;
        let g = u8::from_str_radix(&hex[2..4], 16)
            .map_err(|_| CoreError::InvalidColor(trimmed.to_string()))?;
        let b = u8::from_str_radix(&hex[4..6], 16)
            .map_err(|_| CoreError::InvalidColor(trimmed.to_string()))?;
        Ok(Self::new(r, g, b))
    }

    /// Deterministic preset palette for quick-switching (`1..=8`).
    #[must_use]
    pub const fn preset(index: u8) -> Self {
        match index {
            1 => Self::new(240, 240, 245), // White
            2 => Self::new(235, 87, 87),   // Red
            3 => Self::new(72, 199, 142),  // Green
            4 => Self::new(86, 156, 214),  // Blue
            5 => Self::new(242, 201, 76),  // Yellow
            6 => Self::new(78, 201, 176),  // Cyan
            7 => Self::new(197, 134, 192), // Magenta
            _ => Self::new(20, 20, 24),    // Black
        }
    }
}

/// A single pixel cell in the infinite 2D canvas with LWW CRDT metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PixelCell {
    /// `None` represents erased/transparent.
    pub color: Option<RgbColor>,
    /// Lamport logical timestamp of the last write.
    pub lamport_ts: u64,
    /// Tie-breaking peer node identifier.
    pub node_id: String,
}

/// World pixels per TUI half-block pixel cell when projecting Web vector strokes onto the TUI canvas.
pub const VECTOR_TO_TUI_PIXEL_SCALE: i64 = 4;

/// A single world-space control point in tenths of a world pixel (`10` = `1.0` world px).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StrokePoint {
    /// World X coordinate multiplied by 10.
    pub x10: i64,
    /// World Y coordinate multiplied by 10.
    pub y10: i64,
}

/// Smooth vector ink stroke drawn on the Web infinite canvas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorStroke {
    /// Stable stroke identifier.
    pub id: Uuid,
    /// Ink color.
    pub color: RgbColor,
    /// Stroke width in tenths of a world pixel (e.g. `35` = `3.5px`).
    pub width10: u16,
    /// Ordered polyline points smoothed with quadratic Bezier curves on Web.
    pub points: Vec<StrokePoint>,
    /// Lamport logical timestamp of creation/update.
    pub updated_ts: u64,
    /// Originating peer node identifier.
    pub updated_by: String,
}

/// Sparse infinite 2D pixel whiteboard + HD vector ink strokes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Canvas {
    /// Sparse map of `(world_x, world_y)` -> [`PixelCell`].
    pub pixels: HashMap<(i64, i64), PixelCell>,
    /// Active HD vector strokes keyed by [`Uuid`].
    pub strokes: HashMap<Uuid, VectorStroke>,
    /// Deleted stroke tombstones `(lamport_ts, node_id)` to prevent resurrection.
    pub deleted_strokes: HashMap<Uuid, (u64, String)>,
}

impl Canvas {
    /// Create an empty sparse pixel & vector canvas.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Read the visible color at `(x, y)`, if painted.
    #[must_use]
    pub fn get_color(&self, x: i64, y: i64) -> Option<RgbColor> {
        self.pixels.get(&(x, y)).and_then(|cell| cell.color)
    }

    /// Return active vector strokes sorted deterministically by `(updated_ts, updated_by, id)`.
    #[must_use]
    pub fn sorted_strokes(&self) -> Vec<&VectorStroke> {
        let mut list: Vec<&VectorStroke> = self.strokes.values().collect();
        list.sort_by(|a, b| {
            (a.updated_ts, a.updated_by.as_str(), a.id).cmp(&(
                b.updated_ts,
                b.updated_by.as_str(),
                b.id,
            ))
        });
        list
    }
}

/// Rasterize a [`VectorStroke`] into deduplicated TUI pixel coordinates `(px, py)`
/// so terminal TUI peers can view Web freehand vector drawings on their half-block whiteboard.
#[must_use]
pub fn rasterize_stroke_coords(stroke: &VectorStroke) -> Vec<(i64, i64)> {
    if stroke.points.is_empty() {
        return Vec::new();
    }
    let scale_x10 = VECTOR_TO_TUI_PIXEL_SCALE * 10;
    let radius = (i64::from(stroke.width10) / (scale_x10 * 2)).clamp(0, 3);
    let r2 = radius * radius;
    let mut coords = HashSet::new();

    let mut stamp = |cx: i64, cy: i64| {
        if radius == 0 {
            coords.insert((cx, cy));
            return;
        }
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx * dx + dy * dy <= r2 + (radius - 1).max(0) {
                    coords.insert((cx + dx, cy + dy));
                }
            }
        }
    };

    let to_cell = |pt: StrokePoint| (pt.x10.div_euclid(scale_x10), pt.y10.div_euclid(scale_x10));

    if stroke.points.len() == 1 {
        let (cx, cy) = to_cell(stroke.points[0]);
        stamp(cx, cy);
    } else {
        for pair in stroke.points.windows(2) {
            let (x0, y0) = to_cell(pair[0]);
            let (x1, y1) = to_cell(pair[1]);
            for (cx, cy) in bresenham_line(x0, y0, x1, y1) {
                stamp(cx, cy);
            }
        }
    }

    let mut out: Vec<(i64, i64)> = coords.into_iter().collect();
    out.sort_unstable();
    out
}

/// Non-destructive review comment attached to any widget (Terminal/Markdown/Code/Image).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetComment {
    /// Stable comment UUID.
    pub id: Uuid,
    /// Author node ID.
    pub author_id: String,
    /// Author display name.
    pub author_name: String,
    /// Author hex accent color.
    pub author_color: String,
    /// Optional location anchor (e.g. `"L42-L44"` or `"L18"` or `"Pin(52%,41%)"`).
    #[serde(default)]
    pub anchor: Option<String>,
    /// Comment body text.
    pub body: String,
    /// Creation timestamp (epoch milliseconds).
    pub created_at_ms: u64,
    /// Whether this comment thread item has been resolved.
    #[serde(default)]
    pub resolved: bool,
}

/// Floating widget placed in world space above the pixel canvas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Widget {
    /// Stable widget identifier.
    pub id: Uuid,
    /// Top-left world X coordinate (in terminal columns).
    pub x: i64,
    /// Top-left world Y coordinate (in terminal rows).
    pub y: i64,
    /// Width in terminal columns.
    pub width: u16,
    /// Height in terminal rows.
    pub height: u16,
    /// Stacking order (higher renders on top).
    pub z_index: u32,
    /// Version of the content or Shell metadata. Geometry and screen have their own versions.
    pub updated_ts: u64,
    /// Node ID of the peer that performed the latest update.
    pub updated_by: String,
    /// Variant-specific widget state.
    pub kind: WidgetKind,
    /// Non-destructive review comments attached to this widget.
    #[serde(default)]
    pub comments: Vec<WidgetComment>,
}

/// Collaborative pointer pin placed on an image or architecture diagram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImagePin {
    /// Pin identifier.
    pub id: String,
    /// Owning collaborator node ID.
    pub peer_id: String,
    /// Collaborator display name.
    pub peer_name: String,
    /// Hex accent color (e.g. `#2dd4bf`).
    pub color: String,
    /// Normalized X coordinate in `0..=10000` (fixed-point `nx * 10000`).
    pub nx: i32,
    /// Normalized Y coordinate in `0..=10000` (fixed-point `ny * 10000`).
    pub ny: i32,
    /// Independent Lamport stamp. Older snapshots use the image's revision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<(u64, String)>,
}

/// Variant payload of a floating [`Widget`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WidgetKind {
    /// Collaborative Markdown/code text editor.
    Text {
        /// Window title.
        title: String,
        /// Optional bound local file path for disk write-back.
        #[serde(default)]
        file_path: Option<String>,
        /// Text lines.
        lines: Vec<String>,
        /// Active cursor row.
        cursor_row: usize,
        /// Active cursor column.
        cursor_col: usize,
    },
    /// Embedded PTY shell output view.
    Shell {
        /// Window title.
        title: String,
        /// Node ID of the machine hosting the PTY.
        owner_node_id: String,
        /// Display name of the PTY owner.
        owner_name: String,
        /// Latest terminal screen snapshot lines (synced to peers).
        screen_lines: Vec<String>,
    },
    /// Collaborative syntax-highlighted code file with optional pinned line range.
    Code {
        /// Window title.
        title: String,
        /// Language label (e.g. `Rust`, `TypeScript`, `Python`).
        language: String,
        /// Optional bound local file path for disk write-back.
        #[serde(default)]
        file_path: Option<String>,
        /// Source lines.
        lines: Vec<String>,
        /// Optional collaborative pinned line range `(start_1based, end_1based)`.
        #[serde(default)]
        pinned_range: Option<(usize, usize)>,
    },
    /// Shared image or architecture diagram with collaborative pointer pins.
    Image {
        /// Window title.
        title: String,
        /// Original filename.
        filename: String,
        /// Base64 data URL (`data:image/png;base64,...`).
        data_url: String,
        /// Collaborative discussion pointer pins.
        #[serde(default)]
        pins: Vec<ImagePin>,
    },
}

impl Widget {
    /// Return the widget's display title.
    #[must_use]
    pub fn title(&self) -> &str {
        match &self.kind {
            WidgetKind::Text { title, .. }
            | WidgetKind::Shell { title, .. }
            | WidgetKind::Code { title, .. }
            | WidgetKind::Image { title, .. } => title,
        }
    }
}

/// Viewport offset in world space.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Viewport {
    /// Top-left world X in terminal columns.
    pub offset_x: i64,
    /// Top-left world Y in half-block pixel rows.
    pub offset_y: i64,
}

/// Remote collaborator's world cursor badge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteCursor {
    /// Collaborator node ID.
    pub node_id: String,
    /// Collaborator display name.
    pub user_name: String,
    /// World X coordinate (terminal columns).
    pub x: i64,
    /// World Y coordinate (terminal rows).
    pub y: i64,
    /// Assigned badge color.
    pub color: RgbColor,
}

/// Canvas background grid theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BgTheme {
    /// Dark slate background (`#12141a`).
    #[default]
    Dark,
    /// Light paper background (`#f5f6fa`).
    Light,
}

impl BgTheme {
    /// Return the background RGB color for this theme.
    #[must_use]
    pub const fn bg_rgb(self) -> RgbColor {
        match self {
            Self::Dark => RgbColor::new(18, 20, 26),
            Self::Light => RgbColor::new(245, 246, 250),
        }
    }

    /// Return the subtle grid dot RGB color for this theme.
    #[must_use]
    pub const fn grid_rgb(self) -> RgbColor {
        match self {
            Self::Dark => RgbColor::new(30, 34, 44),
            Self::Light => RgbColor::new(225, 228, 236),
        }
    }
}

pub(crate) type Stamp = (u64, String);

/// Independent clocks for partial updates. A move must never advance the text version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetVersions {
    pub(crate) created: Stamp,
    pub(crate) layout: Stamp,
    pub(crate) screen: Stamp,
    /// Text versions already incorporated or preserved as conflict copies.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) seen: BTreeMap<String, u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) comments: BTreeMap<Uuid, Stamp>,
}

impl WidgetVersions {
    pub(crate) fn initial(widget: &Widget) -> Self {
        let stamp = (widget.updated_ts, widget.updated_by.clone());
        Self {
            created: stamp.clone(),
            layout: stamp.clone(),
            screen: stamp,
            seen: BTreeMap::from([(widget.updated_by.clone(), widget.updated_ts)]),
            comments: BTreeMap::new(),
        }
    }
}

/// Complete replicated room state (canvas pixels + floating widgets + tombstones).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoomState {
    /// Logical room name or token prefix.
    pub room_name: String,
    /// Infinite sparse pixel whiteboard.
    pub canvas: Canvas,
    /// Active floating widgets keyed by [`Uuid`].
    pub widgets: HashMap<Uuid, Widget>,
    /// Serialized alongside widgets, keeping legacy Widget payloads readable.
    pub widget_versions: BTreeMap<Uuid, WidgetVersions>,
    /// Deleted widget tombstones `(lamport_ts, node_id)` to prevent resurrection.
    pub deleted_widgets: HashMap<Uuid, (u64, String)>,
}

impl RoomState {
    /// Create a new empty [`RoomState`].
    #[must_use]
    pub fn new(room_name: impl Into<String>) -> Self {
        Self {
            room_name: room_name.into(),
            canvas: Canvas::new(),
            widgets: HashMap::new(),
            widget_versions: BTreeMap::new(),
            deleted_widgets: HashMap::new(),
        }
    }

    /// Return active widgets sorted by `(z_index, id)` for deterministic rendering.
    #[must_use]
    pub fn sorted_widgets(&self) -> Vec<&Widget> {
        let mut list: Vec<&Widget> = self.widgets.values().collect();
        list.sort_by_key(|w| (w.z_index, w.id));
        list
    }

    /// Return the current maximum `z_index` across all widgets (`0` if empty).
    #[must_use]
    pub fn max_z_index(&self) -> u32 {
        self.widgets.values().map(|w| w.z_index).max().unwrap_or(0)
    }
}

/// Interpolate all integer grid coordinates between `(x0, y0)` and `(x1, y1)` inclusive
/// using Bresenham's line algorithm.
#[must_use]
pub fn bresenham_line(mut x0: i64, mut y0: i64, x1: i64, y1: i64) -> Vec<(i64, i64)> {
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let est = usize::try_from(dx.max(-dy)).unwrap_or(0).saturating_add(1);
    let mut points = Vec::with_capacity(est);

    loop {
        points.push((x0, y0));
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = err.saturating_mul(2);
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
    points
}
