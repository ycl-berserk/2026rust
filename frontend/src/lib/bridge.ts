import type { LocalFileBinding, ShellSession } from "../types/workspace";
import { textDiff } from "./textDiff.ts";

/** The standalone site can supply a single-page, in-memory room instead of HTTP/SSE. */
export interface LocalRoom {
  camera: { x: number; y: number; zoom: number };
  snapshot(): RustFullState;
  subscribe(listener: (event: RustBackendEvent) => void): () => void;
  post(path: string, body: unknown): unknown;
}

export let localRoom: LocalRoom | undefined;
export function installLocalRoom(room: LocalRoom) {
  localRoom = room;
}

export function getBridgeBaseUrl(): string {
  if (localRoom) return window.location.origin;
  if (typeof window === "undefined") return "http://127.0.0.1:9528";
  const params = new URLSearchParams(window.location.search);
  const explicitPort = params.get("bridge");
  const explicitHost = params.get("host");

  // If served directly by `tcanvas-desktop` (e.g. `http://192.168.1.105:9528` on Huawei/Mac/Windows)
  // and no override query is present, talk directly to the same origin!
  if (
    !explicitPort &&
    !explicitHost &&
    window.location.port !== "1420" &&
    window.location.protocol.startsWith("http")
  ) {
    return window.location.origin;
  }

  const host = explicitHost || window.location.hostname || "127.0.0.1";
  const port = explicitPort || "9528";
  return `http://${host}:${port}`;
}

export interface RustImagePin {
  id: string;
  peer_id: string;
  peer_name: string;
  color: string;
  nx: number;
  ny: number;
}

export type RustWidgetKind =
  | {
      Text: {
        title: string;
        file_path?: string | null;
        lines: string[];
        cursor_row: number;
        cursor_col: number;
      };
    }
  | {
      Shell: {
        title: string;
        owner_node_id: string;
        owner_name: string;
        screen_lines: string[];
      };
    }
  | {
      Code: {
        title: string;
        language: string;
        file_path?: string | null;
        lines: string[];
        pinned_range?: [number, number] | null;
      };
    }
  | {
      Image: {
        title: string;
        filename: string;
        data_url: string;
        pins: RustImagePin[];
      };
    };

export interface RustWidgetComment {
  id: string;
  author_id: string;
  author_name: string;
  author_color: string;
  anchor?: string | null;
  body: string;
  created_at_ms: number;
  resolved: boolean;
}

export interface RustWidget {
  id: string;
  x: number;
  y: number;
  width: number;
  height: number;
  z_index: number;
  updated_ts: number;
  updated_by: string;
  kind: RustWidgetKind;
  comments?: RustWidgetComment[];
}

export type Revision = Pick<RustWidget, "updated_ts" | "updated_by">;
type TextPatch = {from: number; to: number; insert: string};
export type WidgetChange =
  | {op: "text"; patch: TextPatch}
  | {op: "code"; patch: TextPatch | null; pinned_range: [number, number] | null}
  | {op: "pins"; pins: RustImagePin[]}
  | {op: "pin"; pin: RustImagePin};

export type WidgetPatch = {
  id: string;
  base: Revision;
  revision: Revision;
  change: WidgetChange;
};

export interface RustPeerPresence {
  node_id: string;
  user_name: string;
  color: string;
  world_x: number;
  world_y: number;
  view_cx?: number;
  view_cy?: number;
  view_zoom_permille?: number;
  active_widget_id?: string | null;
  scroll_permille: number;
  top_line: number;
  label: string;
}

export interface RustChatMessage {
  id: string;
  sender_id: string;
  sender_name: string;
  sender_color: string;
  body: string;
  sent_at_ms: number;
}

export interface RustBackendStatus {
  node_id: string;
  user_name: string;
  name_set: boolean;
  is_local: boolean;
  web_bind: string;
  web_port: number;
  room_token: string;
  recent_rooms?: string[];
  room_file?: string;
  save_error?: string | null;
  os_kind?: string;
  lan_ip?: string;
  tcp_port: number;
  workspace_dir: string;
  peers: Array<{ node_id: string; user_name: string }>;
}

export interface RustRgbColor {
  r: number;
  g: number;
  b: number;
}

export interface RustCanvasPixel {
  x: number;
  y: number;
  color: RustRgbColor | null;
}

export interface RustStrokePoint {
  x10: number;
  y10: number;
}

export interface RustVectorStroke {
  id: string;
  color: RustRgbColor;
  width10: number;
  points: RustStrokePoint[];
  updated_ts: number;
  updated_by: string;
}

export interface RustFullState {
  file_patches?: boolean;
  event_ticket?: string;
  status: RustBackendStatus;
  widgets: RustWidget[];
  pixels?: RustCanvasPixel[];
  strokes?: RustVectorStroke[];
  presences: RustPeerPresence[];
  chat_messages?: RustChatMessage[];
  synced_widget_ids?: string[];
  shell_sessions?: Record<string, ShellSession>;
}

export interface WorkspaceFileEntry {
  path: string;
  name: string;
  is_dir: boolean;
  size: number;
}

export type RustBackendEvent =
  | { type: "peer_connected"; node_id: string; user_name: string }
  | { type: "name_changed"; node_id: string; user_name: string }
  | { type: "peer_disconnected"; node_id: string }
  | { type: "presence_session"; session_id: string; node_id: string; peers: RustBackendStatus["peers"]; presences: RustPeerPresence[] }
  | {
      type: "state_snapshot";
      widgets: RustWidget[];
      pixels?: RustCanvasPixel[];
      strokes?: RustVectorStroke[];
    }
  | { type: "pixels_updated"; pixels: RustCanvasPixel[] }
  | { type: "stroke_upsert"; stroke: RustVectorStroke }
  | { type: "stroke_delete"; id: string }
  | { type: "widget_upsert"; widget: RustWidget }
  | ({ type: "widget_patch" } & WidgetPatch)
  | {
      type: "widget_move_resize";
      id: string;
      x: number;
      y: number;
      width: number;
      height: number;
      z_index: number;
    }
  | { type: "widget_delete"; id: string }
  | { type: "pty_output"; widget_id: string; lines: string[] }
  | { type: "pty_patch"; widget_id: string; from: number; to: number; lines: string[] }
  | { type: "pty_raw"; widget_id: string; data_b64: string; session_id: string; history: boolean }
  | ({ type: "shell_status"; widget_id: string } & ShellSession)
  | { type: "room_save"; ok: boolean; error: string | null }
  | {
      type: "comment_added";
      widget_id: string;
      comment: RustWidgetComment;
    }
  | {
      type: "comment_resolved";
      widget_id: string;
      comment_id: string;
      resolved: boolean;
    }
  | { type: "chat_message"; message: RustChatMessage }
  | { type: "viewport_presence"; presence: RustPeerPresence }
  | {
      type: "widget_sync_mode";
      widget_id: string;
      enabled: boolean;
      by_name: string;
    }
  | {
      type: "shell_permission_request";
      requester_id: string;
      requester_name: string;
      widget_id: string;
    }
  | {
      type: "shell_permission_decision";
      widget_id: string;
      allowed: boolean;
      host_name: string;
    };

let rustBridgeAvailable = false;
let activeRoom: string | undefined;
let filePatches = false;

export function selectBridgeRoom(token?: string, supportsFilePatches = false) {
  activeRoom = token;
  filePatches = supportsFilePatches;
  rustBridgeAvailable = token !== undefined;
}

export function isTauriRuntime(): boolean {
  return (
    typeof window !== "undefined" &&
    Boolean((window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__)
  );
}

export function isRustBridgeConnected(): boolean {
  return rustBridgeAvailable;
}

async function postJson<T>(path: string, body: unknown, conflict?: () => void): Promise<T | null> {
  if (localRoom) return localRoom.post(path.split("?")[0], body) as T | null;
  try {
    const resp = await fetch(`${getBridgeBaseUrl()}${path}`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ ...body as object, room_token: activeRoom }),
    });
    if (resp.status === 409) conflict?.();
    if (!resp.ok) return null;
    return (await resp.json()) as T;
  } catch {
    return null;
  }
}

export async function fetchFullState(): Promise<RustFullState | null> {
  if (localRoom) return localRoom.snapshot();
  try {
    const controller = new AbortController();
    const timer = window.setTimeout(() => controller.abort(), 15000);
    const resp = await fetch(`${getBridgeBaseUrl()}/api/state?subscribe=1`, {
      cache: "no-store",
      signal: controller.signal,
    }).finally(() => window.clearTimeout(timer));
    if (!resp.ok) return null;
    const data = (await resp.json()) as RustFullState;
    return data;
  } catch {
    return null;
  }
}

export function renameNode(name: string) {
  return postJson<RustBackendStatus>("/api/profile/name", { name });
}

export async function sendCanvasPixels(pixels: RustCanvasPixel[]): Promise<boolean> {
  if (pixels.length === 0) return true;
  const resp = await postJson<{ ok: boolean }>("/api/canvas/pixels", { pixels });
  return Boolean(resp?.ok);
}

export async function upsertCanvasStroke(payload: {
  id?: string;
  color: RustRgbColor;
  width10: number;
  points: RustStrokePoint[];
}): Promise<Pick<RustVectorStroke, "id"> | null> {
  return postJson<Pick<RustVectorStroke, "id">>("/api/canvas/stroke/upsert?ack=1", payload);
}

export async function deleteCanvasStroke(id: string): Promise<boolean> {
  const resp = await postJson<{ ok: boolean }>("/api/canvas/stroke/delete", { id });
  return Boolean(resp?.ok);
}

export async function clearCanvasPixels(): Promise<boolean> {
  const resp = await postJson<{ ok: boolean }>("/api/canvas/clear", {});
  return Boolean(resp?.ok);
}

// Guests share the host's workspace, but sign collaboration events independently.
export interface BrowserGuest {
  id: string;
  name: string;
}

export function subscribeRustEvents(
  onEvent: (ev: RustBackendEvent) => void,
  onError?: () => void,
  onPresencePing?: () => void,
  ticket?: string,
): () => void {
  if (localRoom) return localRoom.subscribe(onEvent);
  const query = ticket ? `?ticket=${encodeURIComponent(ticket)}` : "";
  const es = new EventSource(`${getBridgeBaseUrl()}/api/events${query}`);
  if (onPresencePing) es.addEventListener("presence_ping", onPresencePing);
  es.onmessage = (msg) => {
    try {
      const parsed = JSON.parse(msg.data) as RustBackendEvent;
      onEvent(parsed);
    } catch {
      // Ignore SSE keepalive comments
    }
  };
  if (onError) {
    es.onerror = () => onError();
  }
  return () => {
    if (onPresencePing) es.removeEventListener("presence_ping", onPresencePing);
    es.close();
  };
}

export async function upsertRustWidget(req: {
  id?: string;
  create_only?: boolean;
  x: number;
  y: number;
  width: number;
  height: number;
  z_index?: number;
  kind: RustWidgetKind;
  base_content?: string;
}, conflict?: () => void): Promise<(Revision & {kind: RustWidgetKind}) | null> {
  if (!rustBridgeAvailable) return null;
  if (!req.create_only) return postJson<RustWidget>("/api/widget/upsert", req, conflict);
  // The sender already owns the uploaded document/image. Geometry, comments
  // and any server-side normalization arrive on the ordered event stream.
  const reply = await postJson<Revision | RustWidget>("/api/widget/upsert?ack=1", req, conflict);
  return reply && ("kind" in reply ? reply : {...reply, kind:req.kind});
}

export async function patchRustWidget(
  id: string, base: Revision | undefined, change: WidgetChange, conflict: () => void,
): Promise<Revision | null> {
  if (!rustBridgeAvailable) return null;
  return postJson<Revision>("/api/widget/patch", {id, base, change}, conflict);
}

export async function moveResizeRustWidget(req: {
  id: string;
  x: number;
  y: number;
  width: number;
  height: number;
  z_index: number;
}): Promise<boolean> {
  if (!rustBridgeAvailable) return false;
  const res = await postJson<{ ok: boolean }>("/api/widget/move_resize", req);
  return Boolean(res?.ok);
}

export async function deleteRustWidget(id: string): Promise<boolean> {
  if (!rustBridgeAvailable) return false;
  const res = await postJson<{ ok: boolean }>("/api/widget/delete", { id });
  return Boolean(res?.ok);
}

export async function spawnRustPty(req: {
  title: string;
  x: number;
  y: number;
  width: number;
  height: number;
  rows?: number;
  cols?: number;
}): Promise<RustWidget | null> {
  if (!rustBridgeAvailable) return null;
  return postJson<RustWidget>("/api/pty/spawn", req);
}

export async function sendRustPtyInput(
  widgetId: string,
  data: string,
  sessionId: string
): Promise<boolean> {
  if (!rustBridgeAvailable) return false;
  const res = await postJson<{ ok: boolean }>("/api/pty/input", {
    widget_id: widgetId,
    session_id: sessionId,
    data,
  });
  return Boolean(res?.ok);
}

export async function resizeRustPty(
  widgetId: string,
  rows: number,
  cols: number
): Promise<boolean> {
  if (!rustBridgeAvailable) return false;
  const res = await postJson<{ ok: boolean }>("/api/pty/resize", {
    widget_id: widgetId,
    rows,
    cols,
  });
  return Boolean(res?.ok);
}

export async function fetchPtyRawHistory(widgetId: string, sessionId: string | null): Promise<Uint8Array | null> {
  if (!rustBridgeAvailable) return null;
  const res = await postJson<{ data_b64: string; session_id: string | null }>("/api/pty/history", {
    widget_id: widgetId,
  });
  if (!res?.data_b64 || sessionId !== res.session_id) return null;
  return decodeBase64ToBytes(res.data_b64);
}

export function decodeBase64ToBytes(b64: string): Uint8Array {
  const bin = window.atob(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) {
    out[i] = bin.charCodeAt(i);
  }
  return out;
}

export async function addRustComment(req: {
  guest?: BrowserGuest;
  widget_id: string;
  author_color: string;
  anchor?: string | null;
  body: string;
}): Promise<RustWidgetComment | null> {
  if (!rustBridgeAvailable) return null;
  return postJson<RustWidgetComment>("/api/comment/add", {
    ...req,
    anchor: req.anchor ?? null,
  });
}

export async function resolveRustComment(req: {
  widget_id: string;
  comment_id: string;
  resolved: boolean;
}): Promise<boolean> {
  if (!rustBridgeAvailable) return false;
  const res = await postJson<{ ok: boolean }>("/api/comment/resolve", req);
  return Boolean(res?.ok);
}

export async function sendRustChat(req: {
  guest?: BrowserGuest;
  sender_color: string;
  body: string;
}): Promise<RustChatMessage | null> {
  if (!rustBridgeAvailable) return null;
  return postJson<RustChatMessage>("/api/chat/send", req);
}

export async function killRustPty(widgetId?: string): Promise<number> {
  if (!rustBridgeAvailable) return 0;
  const res = await postJson<{ ok: boolean; killed: number }>("/api/pty/kill", {
    widget_id: widgetId ?? null,
  });
  return res?.killed ?? 0;
}

export async function requestHostShell(): Promise<string | null> {
  if (!rustBridgeAvailable) return null;
  const res = await postJson<{ ok: boolean; widget_id: string }>(
    "/api/pty/request_host",
    {}
  );
  return res?.widget_id ?? null;
}

export async function decideHostShell(req: {
  requester_id: string;
  requester_name: string;
  widget_id: string;
  allowed: boolean;
}): Promise<RustWidget | null> {
  if (!rustBridgeAvailable) return null;
  return postJson<RustWidget | null>("/api/pty/decision", req);
}

export async function setWidgetSyncMode(
  widgetId: string,
  enabled: boolean,
  guest?: BrowserGuest
): Promise<boolean> {
  if (!rustBridgeAvailable) return false;
  const res = await postJson<{ ok: boolean }>("/api/widget/sync_mode", {
    guest,
    widget_id: widgetId,
    enabled,
  });
  return Boolean(res?.ok);
}

export async function broadcastRustPresence(req: {
  session_id: string;
  seq: number;
  idle: boolean;
  guest?: BrowserGuest;
  color: string;
  world_x: number;
  world_y: number;
  view_cx: number;
  view_cy: number;
  view_zoom_permille: number;
  active_widget_id?: string | null;
  scroll_permille: number;
  top_line: number;
  label: string;
}): Promise<void> {
  if (!rustBridgeAvailable) return;
  await postJson("/api/presence", {
    ...req,
    fast_heartbeat: true,
    active_widget_id: req.active_widget_id ?? null,
  });
}

export async function listWorkspaceFiles(
  dir = ""
): Promise<WorkspaceFileEntry[]> {
  if (!rustBridgeAvailable) return [];
  const res = await postJson<WorkspaceFileEntry[]>("/api/fs/list", { dir });
  return res ?? [];
}

export async function readWorkspaceFile(
  path: string
): Promise<{ path: string; content: string } | null> {
  if (!rustBridgeAvailable) return null;
  return postJson<{ path: string; content: string }>("/api/fs/read", { path });
}

export async function formatMarkdownViaRust(content: string): Promise<string | null> {
  if (!rustBridgeAvailable) return null;
  const res = await postJson<{ content: string }>("/api/markdown/format", {
    content,
  });
  return res?.content ?? null;
}

export async function connectPeerDirect(addr: string): Promise<string | null> {
  if (!rustBridgeAvailable) return null;
  const res = await postJson<{ ok: boolean; peer_id: string }>(
    "/api/net/connect",
    { addr }
  );
  return res?.peer_id ?? null;
}

export async function forceSaveRoom(): Promise<boolean> {
  if (!rustBridgeAvailable) return false;
  const res = await postJson<{ ok: boolean }>("/api/room/save", {});
  return Boolean(res?.ok);
}

export interface SaveResult {
  ok: boolean;
  downloaded?: boolean;
  path: string;
  fileHandle?: FileSystemFileHandle;
  message: string;
}

async function fileDelta(before: string, after: string) {
  if (!filePatches || before.length < 2048 || !globalThis.crypto?.subtle) return;
  const patch = textDiff(before, after);
  if (!patch || patch.insert.length >= after.length / 2) return;
  const hash = async (text: string) => {
    const bytes = new TextEncoder().encode(text);
    const digest = await crypto.subtle.digest("SHA-256", bytes);
    return Array.from(new Uint8Array(digest), n => n.toString(16).padStart(2,"0")).join("");
  };
  try {
    const [expected_sha256, result_sha256] = await Promise.all([hash(before),hash(after)]);
    return {expected_sha256, result_sha256, patch};
  } catch {
    // Non-secure LAN origins and older WebViews can lack Web Crypto.
    return;
  }
}

export async function saveLocalFile(
  file: LocalFileBinding,
  content: string,
  forceSaveAs = false
): Promise<SaveResult> {
  const fail = (message: string) => ({ok: false, path: file.path, message});
  const changed = "File changed on disk. Review it or save a copy.";
  // Never infer a write target from a window title or a path supplied by a peer.
  if (!forceSaveAs && file.isLocalOwner && file.fileHandle) {
    let writable: FileSystemWritableFileStream | undefined;
    try {
      if (await (await file.fileHandle.getFile()).text() !== file.savedSnapshot) return fail(changed);
      writable = await file.fileHandle.createWritable();
      await writable.write(content);
      await writable.close();
      return { ok: true, path: file.path, fileHandle: file.fileHandle, message: `Saved ${file.path}` };
    } catch {
      await writable?.abort().catch(() => {});
      return fail("Could not write the selected file. Your changes have been kept.");
    }
  }

  if (!forceSaveAs && file.isLocalOwner && file.roomPath && file.path === file.roomPath) {
    if (!rustBridgeAvailable) return fail("Workspace offline. Your changes have been kept.");
    const room = activeRoom;
    const delta = await fileDelta(file.savedSnapshot, content);
    if (!rustBridgeAvailable || room !== activeRoom) return fail("Workspace changed. Your changes have been kept.");
    let conflict = false;
    const res = await postJson<{ok: boolean; path: string}>("/api/fs/write", {
      path: file.path,
      ...(delta ? {delta} : {content, expected_content: file.savedSnapshot}),
    }, () => { conflict = true; });
    if (!res?.ok) return fail(conflict ? changed : "Workspace write failed. Your changes have been kept.");
    return { ok: true, path: res.path, message: `Saved ${res.path}` };
  }

  const suggestedName = file.path.split("/").pop() || "untitled.md";
  const w = window as unknown as {
    showSaveFilePicker?: (opts?: { suggestedName?: string }) => Promise<FileSystemFileHandle>;
  };
  if (!localRoom && w.showSaveFilePicker) {
    try {
      const handle = await w.showSaveFilePicker({ suggestedName });
      const writable = await handle.createWritable();
      await writable.write(content);
      await writable.close();
      return {
        ok: true,
        path: handle.name,
        fileHandle: handle,
        message: `Saved to ${handle.name}`,
      };
    } catch {
      return { ok: false, path: file.path, message: "Save cancelled" };
    }
  }

  const blob = new Blob([content], { type: "text/plain;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = suggestedName;
  a.click();
  URL.revokeObjectURL(url);
  return { ok: true, downloaded: true, path: suggestedName, message: `Downloaded a copy of ${suggestedName}` };
}

export interface OpenedLocalFile {
  workspace?: boolean;
  name: string;
  path: string;
  content: string;
  kind: "markdown" | "code" | "image";
  language: string;
  fileHandle?: FileSystemFileHandle;
  dataUrl?: string;
}

export function detectLanguageFromFilename(name: string): string {
  const ext = name.split(".").pop()?.toLowerCase() ?? "";
  const map: Record<string, string> = {
    rs: "Rust",
    ts: "TypeScript",
    tsx: "TSX",
    js: "JavaScript",
    jsx: "JSX",
    py: "Python",
    go: "Go",
    c: "C",
    cpp: "C++",
    h: "C/C++",
    sh: "Bash",
    bash: "Bash",
    zsh: "Bash",
    json: "JSON",
    toml: "TOML",
    yaml: "YAML",
    yml: "YAML",
    css: "CSS",
    html: "HTML",
    sql: "SQL",
  };
  return map[ext] ?? "Plain";
}

export function classifyFileKind(
  name: string,
  mime = ""
): "markdown" | "code" | "image" {
  const lower = name.toLowerCase();
  if (
    mime.startsWith("image/") ||
    /\.(png|jpe?g|gif|webp|svg|bmp)$/i.test(lower)
  ) {
    return "image";
  }
  if (/\.(md|mdx|markdown)$/i.test(lower)) {
    return "markdown";
  }
  return "code";
}

export async function readDroppedOrPickedFile(
  file: File,
  fileHandle?: FileSystemFileHandle
): Promise<OpenedLocalFile> {
  const kind = classifyFileKind(file.name, file.type);
  if (kind === "image") {
    const dataUrl = await new Promise<string>((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => resolve(String(reader.result ?? ""));
      reader.onerror = () => reject(reader.error);
      reader.readAsDataURL(file);
    });
    return {
      name: file.name,
      path: file.name,
      content: "",
      kind: "image",
      language: "Image",
      fileHandle,
      dataUrl,
    };
  }

  const content = await file.text();
  return {
    name: file.name,
    path: file.name,
    content,
    kind,
    language: detectLanguageFromFilename(file.name),
    fileHandle,
  };
}

export async function pickOsFile(): Promise<OpenedLocalFile | null> {
  const w = window as unknown as {
    showOpenFilePicker?: (opts?: { multiple?: boolean }) => Promise<FileSystemFileHandle[]>;
  };
  if (!localRoom && w.showOpenFilePicker) {
    try {
      const [handle] = await w.showOpenFilePicker({ multiple: false });
      const file = await handle.getFile();
      return readDroppedOrPickedFile(file, handle);
    } catch {
      return null;
    }
  }

  return new Promise<OpenedLocalFile | null>((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.accept =
      ".md,.markdown,.rs,.ts,.tsx,.js,.py,.go,.json,.toml,.yaml,.txt,image/*";
    input.onchange = async () => {
      const file = input.files?.[0];
      if (!file) {
        resolve(null);
        return;
      }
      resolve(await readDroppedOrPickedFile(file));
    };
    input.click();
  });
}

export function downloadDataUrl(dataUrl: string, filename: string): void {
  const a = document.createElement("a");
  a.href = dataUrl;
  a.download = filename;
  a.click();
}
