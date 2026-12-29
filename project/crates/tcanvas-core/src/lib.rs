//! `tcanvas-core` — Pure domain models, CRDT merge logic, Markdown/syntax helpers,
//! and atomic `.tcanvas` persistence. Zero network or TUI dependencies.

pub mod crdt;
pub mod error;
pub mod markdown;
pub mod model;
pub mod storage;
mod text_patch;

pub use crdt::{is_newer_stamp, LamportClock, PixelUpdate, SyncOp};
pub use error::{CoreError, CoreResult};
pub use markdown::{
    char_display_width, classify_text_lines, format_markdown_tables, str_display_width, StyledSpan,
    SyntaxTokenKind,
};
pub use model::{
    bresenham_line, rasterize_stroke_coords, BgTheme, Canvas, ImagePin, PixelCell, RemoteCursor,
    RgbColor, RoomState, StrokePoint, VectorStroke, Viewport, Widget, WidgetComment, WidgetKind,
    VECTOR_TO_TUI_PIXEL_SCALE,
};
pub use storage::{
    default_room_file, load_state, open_room, save_atomic, PixelEntry, RoomDocument,
    TCANVAS_VERSION,
};
pub use text_patch::{row_patches, RowPatch, TextPatch};
