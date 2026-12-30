use std::sync::Arc;
use tcanvas_core::{PixelCell, PixelUpdate, RgbColor, RoomState, SyncOp};
use tcanvas_net::{
    hash_token, perform_handshake, NetError, NetEvent, NetResult, PeerManager, StreamTransport,
    WireMessage,
};
use tokio::sync::RwLock;

#[tokio::test(start_paused = true)]
async fn unresponsive_peer_is_removed_even_when_a_frame_stalls_without_eof() -> NetResult<()> {
    use tokio::io::AsyncWriteExt;
    use tokio::time::{advance, timeout, Duration};
    let token = hash_token("offline");
    let (host, mut events) = PeerManager::new("host", "Alice", token);
    let state = Arc::new(RwLock::new(RoomState::new("offline")));
    let (a, b) = tokio::io::duplex(8192);
    let mut peer = StreamTransport::new(b);
    let (left, right) = tokio::join!(
        host.attach_stream(a, state),
        perform_handshake(&mut peer, "guest", "Bob", token)
    );
    left?;
    right?;
    let (_reader, mut writer) = peer.into_halves();
    assert!(matches!(
        events.recv().await,
        Some(NetEvent::PeerConnected { .. })
    ));
    tcanvas_net::write_frame(
        &mut writer,
        &WireMessage::Heartbeat {
            node_id: "guest".into(),
            seq: 1,
            user_name: None,
        },
    )
    .await?;
    assert!(matches!(
        events.recv().await,
        Some(NetEvent::Message { .. })
    ));
    tokio::task::yield_now().await;
    // Even two very slow fragments count as progress.
    for _ in 0..2 {
        advance(Duration::from_secs(3)).await;
        writer.write_all(&[0]).await?;
        tokio::task::yield_now().await;
        assert_eq!(host.peer_count().await, 1);
    }
    let event = timeout(Duration::from_millis(4100), events.recv())
        .await
        .map_err(|_| NetError::ChannelClosed)?;
    assert!(matches!(event, Some(NetEvent::PeerDisconnected {node_id}) if node_id == "guest"));
    assert_eq!(host.peer_count().await, 0);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn quiet_peers_stay_connected_across_multiple_idle_limits() -> NetResult<()> {
    let token = hash_token("quiet");
    let (host, _host_events) = PeerManager::new("host", "Alice", token);
    let (peer, _peer_events) = PeerManager::new("peer", "Bob", token);
    let (a, b) = tokio::io::duplex(8192);
    let state = || Arc::new(RwLock::new(RoomState::new("quiet")));
    let (left, right) = tokio::join!(
        host.attach_stream(a, state()),
        peer.attach_stream(b, state())
    );
    left?;
    right?;
    tokio::time::sleep(std::time::Duration::from_secs(25)).await;
    assert_eq!(host.peer_count().await, 1);
    assert_eq!(peer.peer_count().await, 1);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn rename_reaches_connected_peers_and_future_handshakes() -> NetResult<()> {
    let token = hash_token("profile");
    let (host, _host_events) = PeerManager::new("host", "节点-1234", token);
    let (peer, mut events) = PeerManager::new("peer", "访客", token);
    let state = || Arc::new(RwLock::new(RoomState::new("profile")));
    let (a, b) = tokio::io::duplex(8192);
    let (connected_a, connected_b) = tokio::join!(
        host.attach_stream(a, state()),
        peer.attach_stream(b, state()),
    );
    connected_a?;
    connected_b?;

    host.clone().set_user_name("新名字".to_owned()).await;
    assert_eq!(host.user_name(), "新名字");
    let rename = tokio::time::timeout(tokio::time::Duration::from_secs(1), async {
        while let Some(event) = events.recv().await {
            if let NetEvent::Message {
                from_node_id,
                msg: WireMessage::Heartbeat { user_name, .. },
            } = event
            {
                return Some((from_node_id, user_name));
            }
        }
        None
    })
    .await
    .map_err(|_| NetError::ChannelClosed)?;
    assert_eq!(rename, Some(("host".to_owned(), Some("新名字".to_owned()))));

    let (later, mut later_events) = PeerManager::new("later", "另一位访客", token);
    let (c, d) = tokio::io::duplex(8192);
    let (connected_c, connected_d) = tokio::join!(
        host.attach_stream(c, state()),
        later.attach_stream(d, state()),
    );
    connected_c?;
    connected_d?;
    assert!(matches!(
        later_events.recv().await,
        Some(NetEvent::PeerConnected { node_id, user_name })
            if node_id == "host" && user_name == "新名字"
    ));
    Ok(())
}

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
