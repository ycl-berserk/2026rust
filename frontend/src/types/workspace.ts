export type WidgetType = "terminal" | "markdown" | "code" | "image";

export type LocalSaveState = "synced" | "modified" | "scratch" | "unverified";

export interface LocalFileBinding {
  /** Display path shown in titlebar, e.g. `docs/architecture.md` */
  path: string;
  /** Whether the current user owns this local file handle */
  isLocalOwner: boolean;
  /** A room path is descriptive. Only an explicit workspace mount can bind it locally. */
  roomPath: string | null;
  /** Only locally authored edits are eligible for automatic write-back. */
  autoWrite?: boolean;
  /** Current disk sync state */
  saveState: LocalSaveState;
  /** Last saved baseline content for Diff preview */
  savedSnapshot: string;
  /** Optional browser FileSystemFileHandle (when opened via File System Access API) */
  fileHandle?: FileSystemFileHandle;
  /** Last saved timestamp label */
  lastSavedAt?: string;
}

export interface TerminalLine {
  id: string;
  text: string;
  tone?: "default" | "prompt" | "ok" | "warn" | "error" | "muted" | "accent";
}

export interface ShellSession {
  state: "running" | "offline" | "snapshot" | "exited";
  session_id: string | null;
  host: string;
}

export interface TerminalPayload {
  ownerName: string;
  shellName: string;
  cwd: string;
  atBottom: boolean;
  session: ShellSession;
  /** Live Rust PTY widget UUID when backed by `tcanvas-desktop` / `tcanvas-pty` */
  rustPtyId?: string;
  lines: TerminalLine[];
}

export interface MarkdownPayload {
  content: string;
  viewMode: "render" | "source";
  file: LocalFileBinding;
}

export interface CodePayload {
  language: string;
  content: string;
  startLine: number;
  pinnedRange: [number, number] | null;
  file: LocalFileBinding;
}

export interface ImagePin {
  id: string;
  peerId: string;
  peerName: string;
  color: string;
  /** Normalized 0..1 coordinates inside image canvas */
  nx: number;
  ny: number;
  note?: string;
}

export interface ImagePayload {
  /** Data URL or built-in vector key (`builtin:topology`) */
  src: string;
  filename: string;
  naturalWidth: number;
  naturalHeight: number;
  pins: ImagePin[];
}

export interface WidgetComment {
  id: string;
  authorId: string;
  authorName: string;
  authorColor: string;
  anchor?: string | null;
  body: string;
  createdAtMs: number;
  resolved: boolean;
}

export interface CanvasWidgetBase {
  id: string;
  type: WidgetType;
  title: string;
  /** World space X coordinate */
  x: number;
  /** World space Y coordinate */
  y: number;
  width: number;
  height: number;
  zIndex: number;
  /** Window-level Sync Scroll lock toggle */
  syncScroll: boolean;
  /** Current scroll ratio 0..1 (used when syncScroll or Follow is active) */
  scrollRatio: number;
  /** Current top visible line index */
  topLine: number;
  /** Non-destructive review comments (never mutates underlying file/terminal) */
  comments: WidgetComment[];
}

export type CanvasWidget =
  | (CanvasWidgetBase & { type: "terminal"; data: TerminalPayload })
  | (CanvasWidgetBase & { type: "markdown"; data: MarkdownPayload })
  | (CanvasWidgetBase & { type: "code"; data: CodePayload })
  | (CanvasWidgetBase & { type: "image"; data: ImagePayload });

export interface WidgetScrollPresence {
  peerId: string;
  peerName: string;
  color: string;
  widgetId: string;
  /** 0..1 normalized position along scrollbar track */
  scrollRatio: number;
  /** Human label like "Bob · L42" or "Bob viewing" */
  label: string;
  /** Optional highlighted line range in code/markdown */
  highlightRange?: [number, number];
}

export interface PeerInfo {
  id: string;
  name: string;
  initials: string;
  color: string;
  avatarBg: string;
  isSelf?: boolean;
  /** An online LAN node can have no open browser and therefore no cursor. */
  hasCursor: boolean;
  /** Current world cursor position on the infinite canvas */
  worldX: number;
  worldY: number;
  /** Peer's camera viewport center & zoom (used by live Follow mode) */
  viewCx?: number;
  viewCy?: number;
  viewZoom?: number;
  /** Active widget being viewed/edited */
  activeWidgetId?: string;
  /** Status label */
  activity: string;
}

export interface CameraState {
  x: number;
  y: number;
  zoom: number;
}

export interface RoomChatMessage {
  id: string;
  senderId: string;
  senderName: string;
  senderColor: string;
  body: string;
  sentAtMs: number;
}

export interface RoomInfo {
  nodeId: string;
  userName: string;
  token: string;
  lanIp: string;
  tcpPort: number;
  osKind: string;
  webBind: string;
  webPort: number;
  isGuest: boolean;
  workspaceDir: string;
  isTauriRuntime: boolean;
  isRustConnected: boolean;
  autoSaveLocal: boolean;
  roomFile: string;
  recentRooms: string[];
  saveError?: string | null;
}

export interface ShellPermissionRequest {
  id: string;
  requesterId: string;
  requesterName: string;
  requesterColor: string;
  commandHint: string;
}
