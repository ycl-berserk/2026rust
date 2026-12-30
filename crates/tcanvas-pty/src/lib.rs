//! `tcanvas-pty` — Embedded pseudo-terminal and `vt100` ANSI screen buffer.

pub mod error;
pub mod terminal;

pub use error::{PtyError, PtyResult};
pub use terminal::{PtyTerminal, RawHistory};
