use crate::backend::{BackendError, WorkspaceBackend};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use tcanvas_core::{SyncOp, WidgetKind};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use uuid::Uuid;

const MAX_HTTP_BODY: usize = 16 * 1024 * 1024;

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
struct WidgetUpsertReq {
    id: Option<Uuid>,
    x: i64,
    y: i64,
    width: u16,
    height: u16,
    z_index: Option<u32>,
    kind: WidgetKind,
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
    widget_id: Uuid,
    enabled: bool,
}

#[derive(Deserialize)]
struct PresenceReq {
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
    path: String,
    content: String,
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
    data_b64: String,
}

#[derive(Deserialize)]
struct CommentAddReq {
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
    sender_color: String,
    body: String,
}

#[derive(Deserialize)]
struct NetConnectReq {
    addr: String,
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
    let listener = TcpListener::bind((bind_host, port)).await?;
    loop {
        let (stream, _) = listener.accept().await?;
        let _ = stream.set_nodelay(true);
        let svc = Arc::clone(&backend);
        tokio::spawn(async move {
            let _ = handle_connection(stream, svc).await;
        });
    }
}

async fn handle_connection(
    mut stream: TcpStream,
    backend: Arc<WorkspaceBackend>,
) -> std::io::Result<()> {
    let Some((method, path, body)) = read_http_request(&mut stream).await? else {
        return Ok(());
    };

    if method == "OPTIONS" {
        return write_http_response(&mut stream, 204, "text/plain", b"").await;
    }

    if method == "GET" && path == "/api/events" {
        return stream_sse(&mut stream, backend).await;
    }

    if method == "GET" && path == "/api/status" {
        let status = backend.status().await;
        return write_json(&mut stream, 200, &status).await;
    }

    if method == "GET" && path == "/api/state" {
        let full = backend.full_state().await;
        return write_json(&mut stream, 200, &full).await;
    }

    if method == "POST" && path == "/api/widget/upsert" {
        let req: WidgetUpsertReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend
            .upsert_widget(
                req.id,
                req.x,
                req.y,
                req.width,
                req.height,
                req.z_index,
                req.kind,
            )
            .await
        {
            Ok(widget) => return write_json(&mut stream, 200, &widget).await,
            Err(e) => return write_json_error(&mut stream, 500, &e.to_string()).await,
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
            Err(e) => return write_json_error(&mut stream, 500, &e.to_string()).await,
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
            Err(e) => return write_json_error(&mut stream, 500, &e.to_string()).await,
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
            Err(e) => return write_json_error(&mut stream, 500, &e.to_string()).await,
        }
    }

    if method == "POST" && path == "/api/pty/input" {
        let req: PtyInputReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend
            .write_pty_input(req.widget_id, req.data.as_bytes())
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
            Err(e) => return write_json_error(&mut stream, 500, &e.to_string()).await,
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
            Err(e) => return write_json_error(&mut stream, 500, &e.to_string()).await,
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
            Err(e) => return write_json_error(&mut stream, 500, &e.to_string()).await,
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
        return write_json(&mut stream, 200, &PtyHistoryResp { data_b64 }).await;
    }

    if method == "POST" && path == "/api/comment/add" {
        let req: CommentAddReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        match backend
            .add_comment(req.widget_id, req.author_color, req.anchor, req.body)
            .await
        {
            Ok(comment) => return write_json(&mut stream, 200, &comment).await,
            Err(e) => return write_json_error(&mut stream, 500, &e.to_string()).await,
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
            Err(e) => return write_json_error(&mut stream, 500, &e.to_string()).await,
        }
    }

    if method == "POST" && path == "/api/chat/send" {
        let req: ChatSendReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        let msg = backend.send_chat(req.sender_color, req.body).await;
        return write_json(&mut stream, 200, &msg).await;
    }

    if method == "POST" && path == "/api/widget/sync_mode" {
        let req: WidgetSyncModeReq = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        backend
            .set_widget_sync_mode(req.widget_id, req.enabled)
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
            )
            .await;
        return write_http_response(&mut stream, 200, "application/json", br#"{"ok":true}"#).await;
    }

    if method == "POST" && path == "/api/fs/list" {
        let req: FsListReq = serde_json::from_slice(&body).unwrap_or(FsListReq { dir: None });
        let dir = req.dir.unwrap_or_default();
        match backend.list_workspace_files(&dir).await {
            Ok(entries) => return write_json(&mut stream, 200, &entries).await,
            Err(e) => return write_json_error(&mut stream, 500, &e.to_string()).await,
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
        match backend.write_local_file(&req.path, req.content).await {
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
            Err(e) => return write_json_error(&mut stream, 500, &e.to_string()).await,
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
            Err(e) => return write_json_error(&mut stream, 500, &e.to_string()).await,
        }
    }

    if method == "POST" && path == "/api/sync/op" {
        let op: SyncOp = match serde_json::from_slice(&body) {
            Ok(v) => v,
            Err(e) => return write_json_error(&mut stream, 400, &e.to_string()).await,
        };
        backend.apply_and_broadcast(op).await;
        return write_http_response(&mut stream, 200, "application/json", br#"{"ok":true}"#).await;
    }

    // Serve built static frontend (`frontend/dist`) for zero-install LAN browser access
    // (Windows / macOS / Linux / Huawei HarmonyOS / tablets opening `http://<LAN_IP>:9528`).
    if method == "GET" && !path.starts_with("/api/") {
        if let Some((mime, bytes)) =
            read_static_frontend_asset(backend.workspace_dir(), &path).await
        {
            return write_http_response(&mut stream, 200, mime, &bytes).await;
        }
    }

    write_json_error(&mut stream, 404, "route not found").await
}

async fn read_static_frontend_asset(
    workspace_dir: &Path,
    req_path: &str,
) -> Option<(&'static str, Vec<u8>)> {
    let dist_dir = workspace_dir.join("frontend").join("dist");
    if !dist_dir.exists() {
        return None;
    }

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

async fn stream_sse(stream: &mut TcpStream, backend: Arc<WorkspaceBackend>) -> std::io::Result<()> {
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

    let mut rx = backend.subscribe();
    let mut keepalive = tokio::time::interval(tokio::time::Duration::from_secs(15));
    loop {
        tokio::select! {
            res = rx.recv() => {
                match res {
                    Ok(ev) => {
                        if let Ok(json) = serde_json::to_string(&ev) {
                            let frame = format!("data: {json}\n\n");
                            if stream.write_all(frame.as_bytes()).await.is_err() {
                                break;
                            }
                            let _ = stream.flush().await;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
            _ = keepalive.tick() => {
                if stream.write_all(b": ping\n\n").await.is_err() {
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
) -> std::io::Result<Option<(String, String, Vec<u8>)>> {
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
    let path = raw_path.split('?').next().unwrap_or("/").to_string();

    let mut content_len: usize = 0;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse::<usize>().unwrap_or(0);
            }
        }
    }

    if content_len > MAX_HTTP_BODY {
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

    Ok(Some((method, path, body)))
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
        404 => "Not Found",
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

async fn write_json_error(stream: &mut TcpStream, status: u16, msg: &str) -> std::io::Result<()> {
    let payload = serde_json::json!({ "error": msg }).to_string();
    write_http_response(stream, status, "application/json", payload.as_bytes()).await
}
