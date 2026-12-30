use crate::backend::{
    parse_user_name, BackendError, BackendEvent, BrowserGuest, CanvasPixelPayload, WebAccess,
    WorkspaceBackend, PRESENCE_PING_INTERVAL,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use tcanvas_core::{RgbColor, StrokePoint, SyncOp};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use uuid::Uuid;

const MAX_HTTP_BODY: usize = tcanvas_net::protocol::MAX_MESSAGE_BYTES;

#[derive(Deserialize)]
struct ProfileNameReq {
    name: String,
}

#[derive(Deserialize)]
struct PtySpawnReq {
    widget_id: Option<Uuid>,
    title: Option<String>,
    x: Option<i64>,
    y: Option<i64>,
    width: Option<u16>,
    height: Option<u16>,
    rows: Option<u16>,
    cols: Option<u16>,
}

#[derive(Deserialize)]
struct PtyInputReq {
    session_id: Option<String>,
    widget_id: Uuid,
    data: String,
}

#[derive(Deserialize)]
struct PtyResizeReq {
    widget_id: Uuid,
    rows: u16,
    cols: u16,
}

#[derive(Deserialize)]
struct PtyKillReq {
    widget_id: Option<Uuid>,
}

#[derive(Deserialize)]
struct PtyDecisionReq {
    requester_id: String,
    requester_name: String,
    widget_id: Uuid,
    allowed: bool,
}

#[derive(Deserialize)]
struct WidgetMoveResizeReq {
    id: Uuid,
    x: i64,
    y: i64,
    width: u16,
    height: u16,
    z_index: u32,
}

#[derive(Deserialize)]
struct WidgetDeleteReq {
    id: Uuid,
}

#[derive(Deserialize)]
struct WidgetSyncModeReq {
    guest: Option<BrowserGuest>,
    widget_id: Uuid,
    enabled: bool,
}

#[derive(Deserialize)]
struct PresenceReq {
    session_id: Option<Uuid>,
    seq: Option<u64>,
    #[serde(default)]
    idle: bool,
    #[serde(default)]
    fast_heartbeat: bool,
    guest: Option<BrowserGuest>,
    color: String,
    world_x: i64,
    world_y: i64,
    #[serde(default)]
    view_cx: i64,
    #[serde(default)]
    view_cy: i64,
    #[serde(default)]
    view_zoom_permille: u16,
    active_widget_id: Option<Uuid>,
    scroll_permille: u16,
    top_line: u32,
    label: String,
}

#[derive(Deserialize)]
struct FsListReq {
    dir: Option<String>,
}

#[derive(Deserialize)]
struct FsReadReq {
    path: String,
}

#[derive(Serialize)]
struct FsReadResp {
    path: String,
    content: String,
}

#[derive(Deserialize)]
struct FsWriteReq {
    expected_content: Option<String>,
    path: String,
    content: Option<String>,
    delta: Option<crate::backend::FilePatch>,
}

#[derive(Serialize)]
struct FsWriteResp {
    ok: bool,
    path: String,
}

#[derive(Deserialize)]
struct FormatMdReq {
    content: String,
}

#[derive(Serialize)]
struct FormatMdResp {
    content: String,
}

#[derive(Deserialize)]
struct PtyHistoryReq {
    widget_id: Uuid,
}

#[derive(Serialize)]
struct PtyHistoryResp {
    session_id: Option<String>,
    data_b64: String,
}

#[derive(Deserialize)]
struct CommentAddReq {
    guest: Option<BrowserGuest>,
    widget_id: Uuid,
    author_color: String,
    anchor: Option<String>,
    body: String,
}

#[derive(Deserialize)]
struct CommentResolveReq {
    widget_id: Uuid,
    comment_id: Uuid,
    resolved: bool,
}

#[derive(Deserialize)]
struct ChatSendReq {
    guest: Option<BrowserGuest>,
    sender_color: String,
    body: String,
}

#[derive(Deserialize)]
struct NetConnectReq {
    addr: String,
}

#[derive(Deserialize)]
struct CanvasPixelsReq {
    pixels: Vec<CanvasPixelPayload>,
}

#[derive(Deserialize)]
struct CanvasStrokeUpsertReq {
    id: Option<Uuid>,
    color: RgbColor,
    width10: u16,
    points: Vec<StrokePoint>,
}

#[derive(Deserialize)]
struct CanvasStrokeDeleteReq {
    id: Uuid,
}

/// Start the low-latency HTTP/1.1 + SSE bridge + optional built-in static web UI hosting.
///
/// Binding to `0.0.0.0` allows any LAN device (Windows, macOS, Linux, Huawei HarmonyOS / tablets)
/// to open `http://<LAN_IP>:<port>` directly in a browser with zero installation.
pub async fn serve_http_bridge(
    backend: Arc<WorkspaceBackend>,
    bind_host: &str,
    port: u16,
) -> Result<(), BackendError> {
    serve_http_bridge_with_frontend(backend, bind_host, port, None).await
}

/// Start the HTTP/1.1 + SSE bridge with an optional explicit static frontend directory.
pub async fn serve_http_bridge_with_frontend(
    backend: Arc<WorkspaceBackend>,
    bind_host: &str,
    port: u16,
    frontend_dir: Option<PathBuf>,
) -> Result<(), BackendError> {
    let listener = TcpListener::bind((bind_host, port)).await?;
    let web_addr = listener.local_addr()?;
    let resolved_dist = Arc::new(resolve_frontend_dist_dir(
        frontend_dir.as_deref(),
        backend.workspace_dir(),
    ));
    if resolved_dist.is_none() {
        eprintln!(
            "[tcanvas-desktop] warning: frontend/dist not found; run `pnpm --dir frontend build` at the repository root or pass --frontend-dir <PATH>"
        );
    }
    if web_addr.ip().is_unspecified() {
        let local_port = web_addr.port();
        let lan_ip = backend.status().await.lan_ip;
        if web_addr.is_ipv6() {
            println!("[tcanvas-desktop] web=http://[::1]:{local_port}");
        } else {
            println!("[tcanvas-desktop] web=http://127.0.0.1:{local_port}");
        }
        if !lan_ip.is_empty() && lan_ip != "127.0.0.1" && lan_ip != "0.0.0.0" {
            println!("[tcanvas-desktop] lan=http://{lan_ip}:{local_port}/?guest=1");
        }
    } else {
        println!("[tcanvas-desktop] web=http://{web_addr}");
    }
    loop {
        let (stream, _) = listener.accept().await?;
        let _ = stream.set_nodelay(true);
        let svc = Arc::clone(&backend);
        let dist = Arc::clone(&resolved_dist);
        tokio::spawn(async move {
            let _ = handle_connection(stream, svc, web_addr, dist.as_deref()).await;
        });
    }
}

async fn handle_connection(
    mut stream: TcpStream,
    backend: Arc<WorkspaceBackend>,
    web_addr: SocketAddr,
    frontend_dist: Option<&Path>,
) -> std::io::Result<()> {
    let Some((method, path, query, body)) = read_http_request(&mut stream).await? else {
        return Ok(());
    };
    let param = |key: &str| {
        query
            .split('&')
            .filter_map(|s| s.split_once('='))
            .find_map(|(k, value)| (k == key).then_some(value))
    };

    if method == "OPTIONS" {
        return write_http_response(&mut stream, 204, "text/plain", b"").await;
    }

    if method == "GET" && path == "/api/events" {
        let ticket = param("ticket").and_then(|val| Uuid::parse_str(val).ok());
        return stream_sse(&mut stream, backend, ticket).await;
    }

    let is_local = stream.peer_addr()?.ip().is_loopback();
    if method == "POST" && path != "/api/sync/op" {
        #[derive(Deserialize)]
        struct TargetRoom {
            room_token: Option<String>,
        }
        if let Ok(TargetRoom {
            room_token: Some(token),
        }) = serde_json::from_slice(&body)
        {
            if !backend.matches_room(&token) {
                return write_json_error(&mut stream, 409, "room changed, reconnect first").await;
            }
        }
    }
    let web = || {
        Some(WebAccess {
            is_local,
            web_bind: web_addr.ip().to_string(),
            web_port: web_addr.port(),
        })
    };

    if method == "GET" && path == "/api/status" {
        let mut status = backend.status().await;
        status.web = web();
        if !is_local {
            status.recent_rooms.clear();
        }
        return write_json(&mut stream, 200, &status).await;
    }

    if method == "GET" && path == "/api/state" {
        let mut full = backend
            .snapshot_for_browser(param("subscribe") == Some("1"))
            .await;
        full.status.web = web();
        if !is_local {
            full.status.recent_rooms.clear();
        }
        return write_json(&mut stream, 200, &full).await;
    }

    if method == "POST" && path == "/api/profile/name" {
        if !is_local {
            return write_json_error(&mut stream, 403, "只有本机可以修改节点昵称").await;
        }
        let req: ProfileNameReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        let name = match parse_user_name(&req.name) {
            Ok(name) => name,
            Err(msg) => return write_json_error(&mut stream, 400, msg).await,
        };
        if let Err(e) = backend.set_user_name(name).await {
            return write_json_error(&mut stream, 500, &e.to_string()).await;
        }
        let mut status = backend.status().await;
        status.web = web();
        return write_json(&mut stream, 200, &status).await;
    }

    if method == "POST" && path == "/api/widget/patch" {
        #[derive(Deserialize)]
        struct PatchRequest {
            id: Uuid,
            base: Option<crate::backend::Revision>,
            change: crate::backend::WidgetChange,
        }
        let req: PatchRequest = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend.patch_widget(req.id, req.base, req.change).await {
            Ok(revision) => return write_json(&mut stream, 200, &revision).await,
            Err(e) => return backend_error(&mut stream, e).await,
        }
    }

    if method == "POST" && path == "/api/widget/upsert" {
        let req: crate::backend::WidgetUpsertReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend.save_widget(req).await {
            Ok(widget) if param("ack") == Some("1") => {
                return write_json(&mut stream, 200, &crate::backend::Revision::from(&widget))
                    .await;
            }
            Ok(widget) => return write_json(&mut stream, 200, &widget).await,
            Err(e) => return backend_error(&mut stream, e).await,
        }
    }

    if method == "POST" && path == "/api/widget/move_resize" {
        let req: WidgetMoveResizeReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend
            .move_resize_widget(req.id, req.x, req.y, req.width, req.height, req.z_index)
            .await
        {
            Ok(()) => {
                return write_http_response(
                    &mut stream,
                    200,
                    "application/json",
                    br#"{"ok":true}"#,
                )
                .await;
            }
            Err(e) => return backend_error(&mut stream, e).await,
        }
    }

    if method == "POST" && path == "/api/widget/delete" {
        let req: WidgetDeleteReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend.delete_widget(req.id).await {
            Ok(()) => {
                return write_http_response(
                    &mut stream,
                    200,
                    "application/json",
                    br#"{"ok":true}"#,
                )
                .await;
            }
            Err(e) => return backend_error(&mut stream, e).await,
        }
    }

    if method == "POST" && path == "/api/pty/spawn" {
        let req: PtySpawnReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        let title = req
            .title
            .unwrap_or_else(|| String::from("shell · @local-pty"));
        match backend
            .spawn_pty(
                req.widget_id,
                title,
                req.x.unwrap_or(110),
                req.y.unwrap_or(110),
                req.width.unwrap_or(560),
                req.height.unwrap_or(340),
                req.rows.unwrap_or(24),
                req.cols.unwrap_or(84),
            )
            .await
        {
            Ok(widget) => return write_json(&mut stream, 200, &widget).await,
            Err(e) => return backend_error(&mut stream, e).await,
        }
    }

    if method == "POST" && path == "/api/pty/input" {
        let req: PtyInputReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend
            .write_pty_input(
                req.widget_id,
                req.data.as_bytes(),
                req.session_id.as_deref(),
            )
            .await
        {
            Ok(()) => {
                return write_http_response(
                    &mut stream,
                    200,
                    "application/json",
                    br#"{"ok":true}"#,
                )
                .await;
            }
            Err(e) => return write_json_error(&mut stream, 404, &e.to_string()).await,
        }
    }

    if method == "POST" && path == "/api/pty/resize" {
        let req: PtyResizeReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend.resize_pty(req.widget_id, req.rows, req.cols) {
            Ok(()) => {
                return write_http_response(
                    &mut stream,
                    200,
                    "application/json",
                    br#"{"ok":true}"#,
                )
                .await;
            }
            // Non-local (remote peer) PTYs are owned by another host — ignore silently without 404 noise.
            Err(crate::backend::BackendError::NotFound(_)) => {
                return write_http_response(
                    &mut stream,
                    200,
                    "application/json",
                    br#"{"ok":false,"remote":true}"#,
                )
                .await;
            }
            Err(e) => return backend_error(&mut stream, e).await,
        }
    }

    if method == "POST" && path == "/api/pty/kill" {
        let req: PtyKillReq =
            serde_json::from_slice(&body).unwrap_or(PtyKillReq { widget_id: None });
        match backend.kill_pty(req.widget_id).await {
            Ok(count) => {
                let payload = format!(r#"{{"ok":true,"killed":{count}}}"#);
                return write_http_response(
                    &mut stream,
                    200,
                    "application/json",
                    payload.as_bytes(),
                )
                .await;
            }
            Err(e) => return backend_error(&mut stream, e).await,
        }
    }

    if method == "POST" && path == "/api/pty/request_host" {
        let wid = backend.request_host_shell().await;
        let payload = format!(r#"{{"ok":true,"widget_id":"{wid}"}}"#);
        return write_http_response(&mut stream, 200, "application/json", payload.as_bytes()).await;
    }

    if method == "POST" && path == "/api/pty/decision" {
        let req: PtyDecisionReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend
            .decide_host_shell(
                req.requester_id,
                req.requester_name,
                req.widget_id,
                req.allowed,
            )
            .await
        {
            Ok(widget) => return write_json(&mut stream, 200, &widget).await,
            Err(e) => return backend_error(&mut stream, e).await,
        }
    }

    if method == "POST" && path == "/api/pty/history" {
        let req: PtyHistoryReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        let data_b64 = backend
            .pty_raw_history_b64(req.widget_id)
            .unwrap_or_default();
        return write_json(
            &mut stream,
            200,
            &PtyHistoryResp {
                data_b64,
                session_id: backend.session_id(req.widget_id),
            },
        )
        .await;
    }

    if method == "POST" && path == "/api/comment/add" {
        let req: CommentAddReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend
            .add_comment(
                req.widget_id,
                req.author_color,
                req.anchor,
                req.body,
                req.guest,
            )
            .await
        {
            Ok(comment) => return write_json(&mut stream, 200, &comment).await,
            Err(e) => return backend_error(&mut stream, e).await,
        }
    }

    if method == "POST" && path == "/api/comment/resolve" {
        let req: CommentResolveReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend
            .resolve_comment(req.widget_id, req.comment_id, req.resolved)
            .await
        {
            Ok(()) => {
                return write_http_response(
                    &mut stream,
                    200,
                    "application/json",
                    br#"{"ok":true}"#,
                )
                .await;
            }
            Err(e) => return backend_error(&mut stream, e).await,
        }
    }

    if method == "POST" && path == "/api/chat/send" {
        let req: ChatSendReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        let msg = backend
            .send_chat(req.sender_color, req.body, req.guest)
            .await;
        return write_json(&mut stream, 200, &msg).await;
    }

    if method == "POST" && path == "/api/widget/sync_mode" {
        let req: WidgetSyncModeReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        backend
            .set_widget_sync_mode(req.widget_id, req.enabled, req.guest)
            .await;
        return write_http_response(&mut stream, 200, "application/json", br#"{"ok":true}"#).await;
    }

    if method == "POST" && path == "/api/presence" {
        let req: PresenceReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        backend
            .broadcast_presence(
                req.color,
                req.world_x,
                req.world_y,
                req.view_cx,
                req.view_cy,
                req.view_zoom_permille,
                req.active_widget_id,
                req.scroll_permille,
                req.top_line,
                req.label,
                req.guest,
                req.session_id,
                req.seq,
                req.idle,
                req.fast_heartbeat,
            )
            .await;
        return write_http_response(&mut stream, 200, "application/json", br#"{"ok":true}"#).await;
    }

    if method == "POST" && path == "/api/fs/list" {
        let req: FsListReq = serde_json::from_slice(&body).unwrap_or(FsListReq { dir: None });
        let dir = req.dir.unwrap_or_default();
        match backend.list_workspace_files(&dir).await {
            Ok(entries) => return write_json(&mut stream, 200, &entries).await,
            Err(e) => return backend_error(&mut stream, e).await,
        }
    }

    if method == "POST" && path == "/api/fs/read" {
        let req: FsReadReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend.read_local_file(&req.path).await {
            Ok((resolved, content)) => {
                return write_json(
                    &mut stream,
                    200,
                    &FsReadResp {
                        path: resolved,
                        content,
                    },
                )
                .await;
            }
            Err(e) => return write_json_error(&mut stream, 404, &e.to_string()).await,
        }
    }

    if method == "POST" && path == "/api/fs/write" {
        let req: FsWriteReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        let result = match (req.content, req.delta, req.expected_content) {
            (Some(content), None, expected) => {
                backend.write_local_file(&req.path, content, expected).await
            }
            (None, Some(delta), None) => backend.patch_local_file(&req.path, delta).await,
            _ => {
                return write_json_error(&mut stream, 400, "expected content or a file patch").await
            }
        };
        match result {
            Ok(resolved) => {
                return write_json(
                    &mut stream,
                    200,
                    &FsWriteResp {
                        ok: true,
                        path: resolved,
                    },
                )
                .await;
            }
            Err(e) => return backend_error(&mut stream, e).await,
        }
    }

    if method == "POST" && path == "/api/markdown/format" {
        let req: FormatMdReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        let formatted = WorkspaceBackend::format_markdown(&req.content);
        return write_json(&mut stream, 200, &FormatMdResp { content: formatted }).await;
    }

    if method == "POST" && path == "/api/net/connect" {
        let req: NetConnectReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        let addr: SocketAddr = match req.addr.trim().parse() {
            Ok(a) => a,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend.connect_peer(addr).await {
            Ok(peer_id) => {
                let payload = format!(r#"{{"ok":true,"peer_id":"{peer_id}"}}"#);
                return write_http_response(
                    &mut stream,
                    200,
                    "application/json",
                    payload.as_bytes(),
                )
                .await;
            }
            Err(e) => return write_json_error(&mut stream, 502, &e.to_string()).await,
        }
    }

    if method == "POST" && path == "/api/room/save" {
        match backend.save_room_now().await {
            Ok(()) => {
                return write_http_response(
                    &mut stream,
                    200,
                    "application/json",
                    br#"{"ok":true}"#,
                )
                .await;
            }
            Err(e) => return backend_error(&mut stream, e).await,
        }
    }

    if method == "POST" && path == "/api/canvas/pixels" {
        let req: CanvasPixelsReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        if let Err(err) = backend.set_pixels_batch(req.pixels).await {
            return backend_error(&mut stream, err).await;
        }
        return write_http_response(&mut stream, 200, "application/json", br#"{"ok":true}"#).await;
    }

    if method == "POST" && path == "/api/canvas/stroke/upsert" {
        let req: CanvasStrokeUpsertReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend
            .upsert_stroke(req.id, req.color, req.width10, req.points)
            .await
        {
            Ok(stroke) if param("ack") == Some("1") => {
                return write_json(&mut stream, 200, &serde_json::json!({"id": stroke.id})).await;
            }
            Ok(stroke) => return write_json(&mut stream, 200, &stroke).await,
            Err(err) => return backend_error(&mut stream, err).await,
        }
    }

    if method == "POST" && path == "/api/canvas/stroke/delete" {
        let req: CanvasStrokeDeleteReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        if let Err(err) = backend.delete_stroke(req.id).await {
            return backend_error(&mut stream, err).await;
        }
        return write_http_response(&mut stream, 200, "application/json", br#"{"ok":true}"#).await;
    }

    if method == "POST" && path == "/api/canvas/clear" {
        if let Err(err) = backend.clear_canvas_pixels().await {
            return backend_error(&mut stream, err).await;
        }
        return write_http_response(&mut stream, 200, "application/json", br#"{"ok":true}"#).await;
    }

    if method == "POST" && path == "/api/sync/op" {
        let op: SyncOp = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        if let Err(err) = backend.apply_and_broadcast(op).await {
            return backend_error(&mut stream, err).await;
        }
        return write_http_response(&mut stream, 200, "application/json", br#"{"ok":true}"#).await;
    }

    // Serve built static frontend (`frontend/dist`) for zero-install LAN browser access
    // (Windows / macOS / Linux / Huawei HarmonyOS / tablets opening `http://<LAN_IP>:9528`).
    if method == "GET" && !path.starts_with("/api/") {
        if let Some((mime, bytes)) =
            read_static_frontend_asset(frontend_dist, backend.workspace_dir(), &path).await
        {
            return write_http_response(&mut stream, 200, mime, &bytes).await;
        }
    }

    write_json_error(&mut stream, 404, "route not found").await
}

/// Locate the built `frontend/dist` directory so `tcanvas` can host the web UI
/// even when invoked from outside the repository root (e.g. after `cargo install`).
#[must_use]
pub fn resolve_frontend_dist_dir(explicit: Option<&Path>, workspace_dir: &Path) -> Option<PathBuf> {
    if let Some(dir) = explicit {
        if dir.is_dir() {
            return Some(dir.to_path_buf());
        }
        let nested = dir.join("dist");
        if nested.is_dir() {
            return Some(nested);
        }
    }

    let mut candidates = vec![workspace_dir.join("frontend").join("dist")];

    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            candidates.push(exe_dir.join("frontend").join("dist"));
            candidates.push(exe_dir.join("..").join("frontend").join("dist"));
            candidates.push(exe_dir.join("..").join("..").join("frontend").join("dist"));
        }
    }

    candidates.push(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("frontend")
            .join("dist"),
    );

    candidates
        .into_iter()
        .find(|p| p.join("index.html").is_file())
}

async fn read_static_frontend_asset(
    pre_resolved_dist: Option<&Path>,
    workspace_dir: &Path,
    req_path: &str,
) -> Option<(&'static str, Vec<u8>)> {
    let dist_dir = match pre_resolved_dist {
        Some(dir) if dir.is_dir() => dir.to_path_buf(),
        _ => resolve_frontend_dist_dir(None, workspace_dir)?,
    };

    let trimmed = req_path.trim_start_matches('/');
    let rel = if trimmed.is_empty() {
        PathBuf::from("index.html")
    } else {
        let mut clean = PathBuf::new();
        for comp in Path::new(trimmed).components() {
            if let Component::Normal(seg) = comp {
                clean.push(seg);
            }
        }
        clean
    };

    let target = dist_dir.join(&rel);
    let fallback = dist_dir.join("index.html");
    let chosen = if target.is_file() { target } else { fallback };
    let mime = guess_mime(&chosen);

    let bytes = tokio::task::spawn_blocking(move || std::fs::read(&chosen))
        .await
        .ok()?
        .ok()?;
    Some((mime, bytes))
}

fn guess_mime(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "json" => "application/json; charset=utf-8",
        "woff2" => "font/woff2",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    }
}

pub(crate) async fn stream_sse(
    stream: &mut TcpStream,
    backend: Arc<WorkspaceBackend>,
    ticket: Option<Uuid>,
) -> std::io::Result<()> {
    // Subscribe before taking the presence snapshot so departures between the
    // initial /api/state fetch and the SSE connection cannot be missed.
    let (rx, initial) = backend.subscribe_events(ticket).await;
    let (session_id, session) = backend.open_presence_session().await;
    let (mut reader, mut writer) = stream.split();
    let mut byte = [0];
    let result = tokio::select! {
        // A closed EventSource sends EOF even when no new events need writing.
        _ = reader.read(&mut byte) => Ok(()),
        res = write_sse(&mut writer, rx, session, initial) => res,
    };
    backend.close_presence_session(session_id).await;
    result
}

async fn write_sse(
    stream: &mut tokio::net::tcp::WriteHalf<'_>,
    mut rx: tokio::sync::broadcast::Receiver<BackendEvent>,
    session: BackendEvent,
    initial: Vec<BackendEvent>,
) -> std::io::Result<()> {
    let headers = concat!(
        "HTTP/1.1 200 OK\r\n",
        "Content-Type: text/event-stream\r\n",
        "Cache-Control: no-cache\r\n",
        "Connection: keep-alive\r\n",
        "Access-Control-Allow-Origin: *\r\n",
        "\r\n",
        ": connected\n\n"
    );
    stream.write_all(headers.as_bytes()).await?;
    stream.flush().await?;

    for ev in std::iter::once(session).chain(initial) {
        let json = serde_json::to_string(&ev)?;
        stream
            .write_all(format!("data: {json}\n\n").as_bytes())
            .await?;
    }
    stream.flush().await?;
    let mut keepalive = tokio::time::interval(PRESENCE_PING_INTERVAL);
    keepalive.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    keepalive.tick().await; // The initial snapshot has just been sent.
    loop {
        tokio::select! {
            res = rx.recv() => {
                match res {
                    Ok(ev) => {
                        let events = match &ev {
                            BackendEvent::Batch { events } => events.as_slice(),
                            _ => std::slice::from_ref(&ev),
                        };
                        for item in events {
                            let json = serde_json::to_string(item)?;
                            stream.write_all(format!("data: {json}\n\n").as_bytes()).await?;
                        }
                        stream.flush().await?;
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => break,
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
            _ = keepalive.tick() => {
                if stream.write_all(b"event: presence_ping\ndata: {}\n\n").await.is_err() {
                    break;
                }
                let _ = stream.flush().await;
            }
        }
    }
    Ok(())
}

async fn read_http_request(
    stream: &mut TcpStream,
) -> std::io::Result<Option<(String, String, String, Vec<u8>)>> {
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    let header_end = loop {
        let n = stream.read(&mut tmp).await?;
        if n == 0 {
            return Ok(None);
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = find_header_end(&buf) {
            break pos;
        }
        if buf.len() > 64 * 1024 {
            return Ok(None);
        }
    };

    let header_str = String::from_utf8_lossy(&buf[..header_end]);
    let mut lines = header_str.lines();
    let first_line = lines.next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let raw_path = parts.next().unwrap_or("/");
    let (path, query) = raw_path.split_once('?').unwrap_or((raw_path, ""));

    let mut content_len: usize = 0;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse::<usize>().unwrap_or(0);
            }
        }
    }

    if content_len > MAX_HTTP_BODY {
        write_json_error(stream, 413, "workspace request exceeds 128 MiB").await?;
        return Ok(None);
    }

    let body_start = header_end + 4;
    let mut body = if buf.len() > body_start {
        buf[body_start..].to_vec()
    } else {
        Vec::new()
    };

    while body.len() < content_len {
        let remaining = content_len - body.len();
        let to_read = remaining.min(tmp.len());
        let n = stream.read(&mut tmp[..to_read]).await?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&tmp[..n]);
    }
    body.truncate(content_len);

    Ok(Some((method, path.to_owned(), query.to_owned(), body)))
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

async fn write_json<T: Serialize>(
    stream: &mut TcpStream,
    status: u16,
    value: &T,
) -> std::io::Result<()> {
    let payload = serde_json::to_vec(value).unwrap_or_default();
    write_http_response(stream, status, "application/json", &payload).await
}

async fn write_http_response(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: &[u8],
) -> std::io::Result<()> {
    let reason = match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        413 => "Payload Too Large",
        502 => "Bad Gateway",
        _ => "Internal Server Error",
    };
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
         Access-Control-Allow-Headers: Content-Type\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(body).await?;
    stream.flush().await
}

async fn backend_error(stream: &mut TcpStream, err: BackendError) -> std::io::Result<()> {
    let status = match err {
        BackendError::Conflict(_) => 409,
        BackendError::NotFound(_) => 404,
        _ => 500,
    };
    write_json_error(stream, status, &err.to_string()).await
}

async fn write_json_error(stream: &mut TcpStream, status: u16, msg: &str) -> std::io::Result<()> {
    let payload = serde_json::json!({ "error": msg }).to_string();
    write_http_response(stream, status, "application/json", payload.as_bytes()).await
}
