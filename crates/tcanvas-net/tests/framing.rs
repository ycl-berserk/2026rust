use std::sync::Arc;
use tcanvas_core::{RoomState, SyncOp, Widget, WidgetKind};
use tcanvas_net::protocol::MAX_FRAME_BYTES;
use tcanvas_net::{
    hash_token, read_frame, write_frame, NetError, NetEvent, NetResult, PeerManager, WireMessage,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{mpsc, RwLock};
use tokio::time::{timeout, Duration};
use uuid::Uuid;

async fn next_message(events: &mut mpsc::UnboundedReceiver<NetEvent>) -> NetResult<WireMessage> {
    timeout(Duration::from_secs(30), async {
        while let Some(event) = events.recv().await {
            match event {
                NetEvent::PeerConnected { .. }
                | NetEvent::Message {
                    msg: WireMessage::Heartbeat { .. },
                    ..
                } => {}
                NetEvent::PeerDisconnected { .. } => break,
                NetEvent::Message { msg, .. } => return Ok(msg),
            }
        }
        Err(NetError::ChannelClosed)
    })
    .await
    .map_err(|_| NetError::ChannelClosed)?
}

#[tokio::test]
async fn large_room_then_incremental_image_and_small_message_stay_in_order() -> NetResult<()> {
    let token = hash_token("images");
    let (host, _host_events) = PeerManager::new("host", "A", token);
    let (peer, mut events) = PeerManager::new("peer", "B", token);
    let mut room = RoomState::new("images");
    let id = Uuid::new_v4();
    room.merge_widget(&Widget {
        id,
        x: 0,
        y: 0,
        width: 320,
        height: 200,
        z_index: 1,
        updated_ts: 1,
        updated_by: "host".into(),
        kind: WidgetKind::Image {
            title: "image".into(),
            filename: "image.png".into(),
            data_url: "A".repeat(MAX_FRAME_BYTES),
            pins: Vec::new(),
        },
        comments: Vec::new(),
    });
    let (a, b) = tokio::io::duplex(65_536);
    let (left, right) = tokio::join!(
        host.attach_stream(a, Arc::new(RwLock::new(room))),
        peer.attach_stream(b, Arc::new(RwLock::new(RoomState::new("images"))))
    );
    left?;
    right?;
    let WireMessage::FullStateSnapshot { state, .. } = next_message(&mut events).await? else {
        return Err(NetError::Codec("expected room snapshot".into()));
    };
    let mut widget = state
        .into_state()
        .widgets
        .remove(&id)
        .ok_or(NetError::ChannelClosed)?;
    let WidgetKind::Image { data_url, .. } = &mut widget.kind else {
        return Err(NetError::Codec("expected image".into()));
    };
    assert_eq!(data_url.len(), MAX_FRAME_BYTES);
    assert!(data_url.bytes().all(|b| b == b'A'));
    data_url.push_str("尾部");
    widget.updated_ts = 2;
    host.broadcast(WireMessage::SyncOp {
        from_node_id: "host".into(),
        op: SyncOp::UpsertWidget { widget },
    })
    .await;
    let session = WireMessage::ShellSession {
        widget_id: id,
        session_id: "launch".into(),
        active: true,
    };
    assert!(host.try_send_to("peer", session.clone()).await);
    assert!(!host.try_send_to("unknown", session.clone()).await);
    let WireMessage::SyncOp {
        op: SyncOp::UpsertWidget { widget },
        ..
    } = next_message(&mut events).await?
    else {
        return Err(NetError::Codec("expected image update".into()));
    };
    assert!(matches!(widget.kind, WidgetKind::Image { data_url, .. }
        if data_url.len() == MAX_FRAME_BYTES + "尾部".len() && data_url.ends_with("尾部")));
    assert_eq!(next_message(&mut events).await?, session);
    Ok(())
}

#[tokio::test]
async fn old_peer_gets_compatible_output_and_can_disconnect() -> NetResult<()> {
    let token = hash_token("legacy");
    let (host, mut events) = PeerManager::new("host", "A", token);
    let (a, mut b) = tokio::io::duplex(8192);
    let hello = serde_json::json!({"Handshake": {
        "node_id": "old", "user_name": "B", "token_hash": token
    }})
    .to_string();
    b.write_u32(hello.len() as u32).await?;
    b.write_all(hello.as_bytes()).await?;
    host.attach_stream(a, Arc::new(RwLock::new(RoomState::new("legacy"))))
        .await?;
    assert!(matches!(
        events.recv().await,
        Some(NetEvent::PeerConnected { .. })
    ));
    assert!(matches!(
        read_frame(&mut b).await?,
        Some(WireMessage::Handshake { .. })
    ));
    assert!(matches!(
        read_frame(&mut b).await?,
        Some(WireMessage::FullStateSnapshot { .. })
    ));
    let id = Uuid::new_v4();
    host.broadcast(WireMessage::ShellSession {
        widget_id: id,
        session_id: "launch".into(),
        active: true,
    })
    .await;
    host.broadcast(WireMessage::RemoteShellRawV2 {
        widget_id: id,
        session_id: "launch".into(),
        bytes: vec![97, 98],
        history: false,
    })
    .await;
    assert_eq!(
        timeout(Duration::from_secs(2), read_frame(&mut b))
            .await
            .map_err(|_| NetError::ChannelClosed)??,
        Some(WireMessage::RemoteShellRaw {
            widget_id: id,
            bytes: vec![97, 98]
        })
    );
    drop(b);
    assert!(matches!(
        timeout(Duration::from_secs(2), events.recv()).await,
        Ok(Some(NetEvent::PeerDisconnected { .. }))
    ));
    assert_eq!(host.peer_count().await, 0);
    Ok(())
}

#[tokio::test]
async fn v2_still_gets_session_messages_and_full_operations_without_presence_left() -> NetResult<()>
{
    let token = hash_token("v2");
    let (host, _events) = PeerManager::new("host", "A", token);
    let (a, mut b) = tokio::io::duplex(8192);
    write_frame(
        &mut b,
        &WireMessage::Handshake {
            node_id: "v2-peer".into(),
            user_name: "B".into(),
            token_hash: token,
            protocol: 2,
        },
    )
    .await?;
    host.attach_stream(a, Arc::new(RwLock::new(RoomState::new("v2"))))
        .await?;
    assert!(matches!(
        read_frame(&mut b).await?,
        Some(WireMessage::Handshake { .. })
    ));
    assert!(matches!(
        read_frame(&mut b).await?,
        Some(WireMessage::FullStateSnapshot { .. })
    ));
    host.broadcast(WireMessage::PresenceLeft {
        node_id: "host".into(),
    })
    .await;
    let widget_id = Uuid::new_v4();
    let output = |lamport_ts| WireMessage::SyncOp {
        from_node_id: "host".into(),
        op: SyncOp::ShellOutputUpdate {
            widget_id,
            screen_lines: vec!["command".repeat(100)],
            lamport_ts,
            node_id: "host".into(),
        },
    };
    for msg in [
        WireMessage::ShellSession {
            widget_id,
            session_id: "live".into(),
            active: true,
        },
        output(1),
        output(2),
    ] {
        host.broadcast(msg.clone()).await;
        assert_eq!(
            timeout(Duration::from_secs(2), read_frame(&mut b))
                .await
                .map_err(|_| NetError::ChannelClosed)??,
            Some(msg)
        );
    }
    Ok(())
}

#[tokio::test]
async fn only_v4_peers_receive_terminal_row_deltas_after_a_snapshot() -> NetResult<()> {
    let token = hash_token("terminal");
    for protocol in [3, 4] {
        let (host, _events) = PeerManager::new("host", "A", token);
        let (a, mut b) = tokio::io::duplex(16_384);
        write_frame(
            &mut b,
            &WireMessage::Handshake {
                node_id: "guest".into(),
                user_name: "B".into(),
                token_hash: token,
                protocol,
            },
        )
        .await?;
        let mut state = RoomState::new("terminal");
        let widget_id = Uuid::new_v4();
        let mut screen_lines: Vec<_> = (0..30)
            .map(|i| format!("{i} {}", "test".repeat(20)))
            .collect();
        state.merge_widget(&Widget {
            id: widget_id,
            x: 0,
            y: 0,
            width: 80,
            height: 30,
            z_index: 1,
            updated_ts: 1,
            updated_by: "host".into(),
            comments: Vec::new(),
            kind: WidgetKind::Shell {
                title: "tty".into(),
                owner_name: "A".into(),
                owner_node_id: "host".into(),
                screen_lines: screen_lines.clone(),
            },
        });
        host.attach_stream(a, Arc::new(RwLock::new(state))).await?;
        assert!(matches!(
            read_frame(&mut b).await?,
            Some(WireMessage::Handshake { protocol: 4, .. })
        ));
        assert!(matches!(
            read_frame(&mut b).await?,
            Some(WireMessage::FullStateSnapshot { .. })
        ));
        screen_lines.remove(0);
        screen_lines.push("last".into());
        let output = WireMessage::SyncOp {
            from_node_id: "host".into(),
            op: SyncOp::ShellOutputUpdate {
                widget_id,
                screen_lines,
                lamport_ts: 2,
                node_id: "host".into(),
            },
        };
        host.broadcast(output.clone()).await;
        let length = timeout(Duration::from_secs(2), b.read_u32())
            .await
            .map_err(|_| NetError::ChannelClosed)?? as usize;
        assert!(length < 4096);
        let mut packet = vec![0; length];
        b.read_exact(&mut packet).await?;
        if protocol == 3 {
            assert_eq!(
                serde_json::from_slice::<WireMessage>(&packet).ok(),
                Some(output)
            );
        } else {
            assert!(length < 320);
            let msg: serde_json::Value =
                serde_json::from_slice(&packet).map_err(|e| NetError::Codec(e.to_string()))?;
            assert_eq!(msg[2]["rows"][1]["lines"][0], "last");
        }
    }
    Ok(())
}

#[tokio::test]
async fn small_packets_keep_original_framing_and_truncation_is_an_error() -> NetResult<()> {
    let msg = WireMessage::Heartbeat {
        node_id: "A".into(),
        seq: 9,
        user_name: None,
    };
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &msg).await?;
    let payload = br#"{"Heartbeat":{"node_id":"A","seq":9}}"#;
    assert_eq!(&bytes[..4], &(payload.len() as u32).to_be_bytes());
    assert_eq!(&bytes[4..], payload);
    assert_eq!(read_frame(&mut bytes.as_slice()).await?, Some(msg));
    assert!(read_frame(&mut &bytes[..0]).await?.is_none());
    assert!(read_frame(&mut &bytes[..2]).await.is_err());
    assert!(read_frame(&mut &bytes[..bytes.len() - 1]).await.is_err());
    let over = (MAX_FRAME_BYTES as u32 + 1).to_be_bytes();
    assert!(matches!(
        read_frame(&mut over.as_slice()).await,
        Err(NetError::Codec(_))
    ));
    Ok(())
}
