use std::sync::Arc;
use tcanvas_core::{PixelCell, PixelUpdate, RgbColor, RoomState, SyncOp};
use tcanvas_net::{
    hash_token, perform_handshake, NetError, NetEvent, NetResult, PeerManager, StreamTransport,
    WireMessage,
};
use tokio::sync::RwLock;

#[tokio::test(start_paused = true)]
async fn invalid_token_is_rejected_over_duplex() -> NetResult<()> {
    let (client_stream, server_stream) = tokio::io::duplex(8192);
    let mut client = StreamTransport::new(client_stream);
    let mut server = StreamTransport::new(server_stream);

    let server_hash = hash_token("correct-room-token");
    let wrong_hash = hash_token("wrong-token");

    let server_task =
        tokio::spawn(
            async move { perform_handshake(&mut server, "srv", "Server", server_hash).await },
        );
    let client_task =
        tokio::spawn(
            async move { perform_handshake(&mut client, "cli", "Client", wrong_hash).await },
        );

    let (srv_res, cli_res) = tokio::join!(server_task, client_task);
    let srv_err = srv_res.map_err(|_| NetError::ChannelClosed)?;
    let cli_err = cli_res.map_err(|_| NetError::ChannelClosed)?;

    assert!(matches!(srv_err, Err(NetError::AuthFailed)));
    assert!(matches!(cli_err, Err(NetError::AuthFailed)));
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn two_peer_sync_over_duplex_converges() -> NetResult<()> {
    let token_hash = hash_token("lan-room-99");
    let (mgr_a, mut rx_a) = PeerManager::new("node-a", "Alice", token_hash);
    let (mgr_b, mut rx_b) = PeerManager::new("node-b", "Bob", token_hash);

    let state_a = Arc::new(RwLock::new(RoomState::new("lan-room-99")));
    let state_b = Arc::new(RwLock::new(RoomState::new("lan-room-99")));

    // Pre-populate state_a with a pixel before Bob joins
    {
        let mut guard = state_a.write().await;
        guard.apply_op(&SyncOp::SetPixelsBatch {
            pixels: vec![PixelUpdate {
                x: 1,
                y: 2,
                cell: PixelCell {
                    color: Some(RgbColor::new(235, 87, 87)),
                    lamport_ts: 1,
                    node_id: String::from("node-a"),
                },
            }],
        });
    }

    let (stream_a, stream_b) = tokio::io::duplex(65_536);
    let st_a = Arc::clone(&state_a);
    let st_b = Arc::clone(&state_b);
    let m_a = mgr_a.clone();
    let m_b = mgr_b.clone();

    let join_a = tokio::spawn(async move { m_a.attach_stream(stream_a, st_a).await });
    let join_b = tokio::spawn(async move { m_b.attach_stream(stream_b, st_b).await });
    let (res_a, res_b) = tokio::join!(join_a, join_b);
    assert_eq!(res_a.map_err(|_| NetError::ChannelClosed)??, "node-b");
    assert_eq!(res_b.map_err(|_| NetError::ChannelClosed)??, "node-a");

    // Bob receives Alice's FullStateSnapshot
    while let Ok(Some(ev)) =
        tokio::time::timeout(tokio::time::Duration::from_millis(20), rx_b.recv()).await
    {
        if let NetEvent::Message {
            msg: WireMessage::FullStateSnapshot { state, .. },
            ..
        } = ev
        {
            state_b.write().await.merge_state(&state.into_state());
        }
    }
    assert_eq!(
        state_b.read().await.canvas.get_color(1, 2),
        Some(RgbColor::new(235, 87, 87))
    );

    // Bob broadcasts an incremental SyncOp to Alice
    let op = SyncOp::SetPixelsBatch {
        pixels: vec![PixelUpdate {
            x: 4,
            y: 5,
            cell: PixelCell {
                color: Some(RgbColor::new(72, 199, 142)),
                lamport_ts: 2,
                node_id: String::from("node-b"),
            },
        }],
    };
    mgr_b
        .broadcast(WireMessage::SyncOp {
            from_node_id: String::from("node-b"),
            op: op.clone(),
        })
        .await;

    while let Ok(Some(ev)) =
        tokio::time::timeout(tokio::time::Duration::from_millis(20), rx_a.recv()).await
    {
        if let NetEvent::Message {
            msg: WireMessage::SyncOp { op: remote_op, .. },
            ..
        } = ev
        {
            state_a.write().await.apply_op(&remote_op);
        }
    }
    assert_eq!(
        state_a.read().await.canvas.get_color(4, 5),
        Some(RgbColor::new(72, 199, 142))
    );

    Ok(())
}
