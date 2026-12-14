use crate::error::{NetError, NetResult};
use crate::protocol::{read_frame, write_frame, DiscoveryBeacon, WireMessage, PROTOCOL_VERSION};
use std::future::Future;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use tokio::io::{AsyncRead, AsyncWrite, ReadHalf, WriteHalf};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::sync::{mpsc, watch};
use tokio::time::{interval, Duration};

/// Default UDP port for LAN peer discovery beacons.
pub const DEFAULT_UDP_PORT: u16 = 9527;

/// Trait abstracting bidirectional frame transport over TCP or in-memory streams.
pub trait FrameTransport: Send {
    /// Send a single [`WireMessage`].
    fn send(&mut self, msg: &WireMessage) -> impl Future<Output = NetResult<()>> + Send;

    /// Receive the next [`WireMessage`], or `None` on EOF.
    fn recv(&mut self) -> impl Future<Output = NetResult<Option<WireMessage>>> + Send;
}

/// [`FrameTransport`] implementation over any `tokio` `AsyncRead + AsyncWrite` stream
/// (such as `TcpStream` or `tokio::io::DuplexStream`).
pub struct StreamTransport<S> {
    reader: ReadHalf<S>,
    writer: WriteHalf<S>,
}

impl<S: AsyncRead + AsyncWrite + Unpin + Send> StreamTransport<S> {
    /// Wrap a bidirectional async stream.
    pub fn new(stream: S) -> Self {
        let (reader, writer) = tokio::io::split(stream);
        Self { reader, writer }
    }

    /// Split into independent reader and writer halves for concurrent read/write tasks.
    pub fn into_halves(self) -> (ReadHalf<S>, WriteHalf<S>) {
        (self.reader, self.writer)
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin + Send> FrameTransport for StreamTransport<S> {
    async fn send(&mut self, msg: &WireMessage) -> NetResult<()> {
        write_frame(&mut self.writer, msg).await
    }

    async fn recv(&mut self) -> NetResult<Option<WireMessage>> {
        read_frame(&mut self.reader).await
    }
}

/// Perform mutual token-authenticated handshake over a [`FrameTransport`].
///
/// Returns `(remote_node_id, remote_user_name)` on success or [`NetError::AuthFailed`]
/// if the peer's `token_hash` does not match `expected_token_hash`.
pub async fn perform_handshake<T: FrameTransport>(
    transport: &mut T,
    local_node_id: &str,
    local_user_name: &str,
    expected_token_hash: [u8; 32],
) -> NetResult<(String, String)> {
    let (id, name, _) = handshake_with_version(
        transport,
        local_node_id,
        local_user_name,
        expected_token_hash,
    )
    .await?;
    Ok((id, name))
}

pub(crate) async fn handshake_with_version<T: FrameTransport>(
    transport: &mut T,
    local_node_id: &str,
    local_user_name: &str,
    expected_token_hash: [u8; 32],
) -> NetResult<(String, String, u8)> {
    let hello = WireMessage::Handshake {
        node_id: local_node_id.to_string(),
        user_name: local_user_name.to_string(),
        token_hash: expected_token_hash,
        protocol: PROTOCOL_VERSION,
    };
    transport.send(&hello).await?;

    match transport.recv().await? {
        Some(WireMessage::Handshake {
            node_id,
            user_name,
            token_hash,
            protocol,
        }) => {
            if token_hash != expected_token_hash {
                return Err(NetError::AuthFailed);
            }
            Ok((node_id, user_name, protocol))
        }
        Some(_) => Err(NetError::AuthFailed),
        None => Err(NetError::ChannelClosed),
    }
}

/// Bind a TCP listener on `0.0.0.0:0` for incoming peer connections.
pub async fn bind_tcp_listener() -> NetResult<(TcpListener, u16)> {
    let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0))).await?;
    let port = listener.local_addr()?.port();
    Ok((listener, port))
}

/// Connect outbound via TCP to `addr`.
pub async fn connect_tcp(addr: SocketAddr) -> NetResult<StreamTransport<TcpStream>> {
    let stream = TcpStream::connect(addr).await?;
    let _ = stream.set_nodelay(true);
    Ok(StreamTransport::new(stream))
}

/// Spawn a UDP beacon broadcaster (every 2s) and listener for peers sharing `token_hash`.
pub async fn spawn_udp_discovery(
    udp_port: u16,
    tcp_port: u16,
    local_node_id: String,
    local_user_name: watch::Receiver<String>,
    token_hash: [u8; 32],
) -> NetResult<mpsc::UnboundedReceiver<(SocketAddr, DiscoveryBeacon)>> {
    let bind_addr = SocketAddr::from((Ipv4Addr::UNSPECIFIED, udp_port));
    // If another local node already holds `udp_port` (e.g. same-machine dual launch),
    // fall back to an ephemeral port so this node still announces itself over LAN & loopback!
    let socket = match UdpSocket::bind(bind_addr).await {
        Ok(s) => Arc::new(s),
        Err(_) => Arc::new(UdpSocket::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0))).await?),
    };
    let _ = socket.set_broadcast(true);

    let (tx, rx) = mpsc::unbounded_channel();

    let bcast_sock = Arc::clone(&socket);
    let mut beacon = DiscoveryBeacon {
        node_id: local_node_id.clone(),
        user_name: String::new(),
        token_hash,
        tcp_port,
    };
    tokio::spawn(async move {
        let mut ticker = interval(Duration::from_secs(2));
        let bcast_target = SocketAddr::from((Ipv4Addr::BROADCAST, udp_port));
        let local_target = SocketAddr::from((Ipv4Addr::LOCALHOST, udp_port));
        loop {
            ticker.tick().await;
            beacon.user_name.clone_from(&local_user_name.borrow());
            if let Ok(bytes) = serde_json::to_vec(&beacon) {
                let _ = bcast_sock.send_to(&bytes, bcast_target).await;
                let _ = bcast_sock.send_to(&bytes, local_target).await;
            }
        }
    });

    let recv_sock = Arc::clone(&socket);
    tokio::spawn(async move {
        let mut buf = [0u8; 2048];
        while let Ok((len, src)) = recv_sock.recv_from(&mut buf).await {
            if let Ok(beacon) = serde_json::from_slice::<DiscoveryBeacon>(&buf[..len]) {
                if beacon.token_hash == token_hash && beacon.node_id != local_node_id {
                    let peer_addr = SocketAddr::new(src.ip(), beacon.tcp_port);
                    if tx.send((peer_addr, beacon)).is_err() {
                        break;
                    }
                }
            }
        }
    });

    Ok(rx)
}
