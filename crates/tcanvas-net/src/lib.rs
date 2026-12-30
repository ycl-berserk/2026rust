//! `tcanvas-net` — LAN UDP discovery, TCP length-prefixed framing, token auth, and peer sync.

mod delta;
pub mod error;
pub mod protocol;
pub mod session;
pub mod transport;

pub use error::{NetError, NetResult};
pub use protocol::{hash_token, read_frame, write_frame, DiscoveryBeacon, WireMessage};
pub use session::{NetEvent, PeerManager};
pub use transport::{perform_handshake, FrameTransport, StreamTransport, DEFAULT_UDP_PORT};
