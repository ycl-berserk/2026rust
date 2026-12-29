import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  DownloadSimple,
  FileText,
  FolderOpen,
  TerminalWindow,
} from "@phosphor-icons/react";
import { BottomDock, type CanvasTool } from "./components/BottomDock";
import {
  CanvasDrawingLayer,
  type DrawCanvas,
  findHitPixels,
  findHitStrokeIds,
  hexToRgb,
  pixelKey,
  worldToStrokePoint,
} from "./components/CanvasDrawingLayer";
import { CanvasWindow } from "./components/CanvasWindow";
import { CommandPalette } from "./components/CommandPalette";
import { EdgePeerIndicators } from "./components/EdgePeerIndicators";
import { NameDialog } from "./components/NameDialog";
import { RoomChatPanel } from "./components/RoomChatPanel";
import { SecurityToast } from "./components/SecurityToast";
import { TopHud } from "./components/TopHud";
import { WorkspaceFilePicker } from "./components/WorkspaceFilePicker";
import { CodeWidget } from "./components/widgets/CodeWidget";
import { ImageWidget } from "./components/widgets/ImageWidget";
import {
  LocalSavePill,
  MarkdownWidget,
} from "./components/widgets/MarkdownWidget";
import { TerminalWidget } from "./components/widgets/TerminalWidget";
import { MIN_ZOOM, useSmoothCamera } from "./hooks/useSmoothCamera";
import {
  addRustComment,
  broadcastRustPresence,
  classifyFileKind,
  clearCanvasPixels,
  connectPeerDirect,
  decideHostShell,
  decodeBase64ToBytes,
  deleteCanvasStroke,
  getBridgeBaseUrl,
  localRoom,
  selectBridgeRoom,
  detectLanguageFromFilename,
  downloadDataUrl,
  fetchFullState,
  forceSaveRoom,
  formatMarkdownViaRust,
  isTauriRuntime,
  killRustPty,
  type RustCanvasPixel,
  type RustVectorStroke,
  type RustWidget,
  pickOsFile,
  readDroppedOrPickedFile,
  readWorkspaceFile,
  requestHostShell,
  resizeRustPty,
  resolveRustComment,
  saveLocalFile,
  sendCanvasPixels,
  sendRustChat,
  sendRustPtyInput,
  setWidgetSyncMode,
  spawnRustPty,
  subscribeRustEvents,
  upsertCanvasStroke,

  type OpenedLocalFile,
} from "./lib/bridge";
import { RoomQueue } from "./lib/roomQueue";
import { DrawingQueue } from "./lib/drawingQueue";
import { AutoSave, isDocument, loadOffline, readView, rememberMount, saveOffline, saveView, verifyMount } from "./lib/workspaceState";
import { emitPtyRawBytes } from "./lib/ptyBus";
import { useI18n } from "./lib/i18n";
import { generateUuid, MOD_PREFIX } from "./lib/platform";
import { guestAuthor, resolveProfile } from "./lib/profile";
import { participantSnapshot, peerInfo, PresenceThrottle, scrollPresence, shouldSyncScroll } from "./lib/presence";
import { useTheme } from "./lib/theme";
import {
  acknowledgeFile,
  editBinding,
  deterministicPeerColor,
  linesToTerminalLines,
  patchTerminalLines,
  rustCommentToUi,
  rustWidgetToCanvas,
  updateWidgetContent,
} from "./lib/widgetCodec";
import type {
  CanvasWidget,
  PeerInfo,
  RoomChatMessage,
  RoomInfo,
  ShellPermissionRequest,
  WidgetScrollPresence,
} from "./types/workspace";

export function App({ renderHeader }: { renderHeader?: (fit: () => void, focus: (id: string) => void) => React.ReactNode } = {}) {
  const { t } = useI18n();
  const { theme } = useTheme();
  const tRef = useRef(t);
  tRef.current = t;
  const [offlineDrafts, setOfflineDrafts] = useState(() => localRoom ? [] : loadOffline());
  const [widgets, renderWidgets] = useState<CanvasWidget[]>(offlineDrafts);
  const widgetsRef = useRef<CanvasWidget[]>(widgets);
  const scopeRef = useRef("");
  const offlineSaveFailed = useRef(false);
  // Event handlers can run several times before the next React commit (typing,
  // SSE, save completion). Apply them once, in order, outside render updaters.
  const setWidgets = useCallback((update: CanvasWidget[] | ((prev: CanvasWidget[]) => CanvasWidget[])) => {
    const next = typeof update === "function" ? update(widgetsRef.current) : update;
    if (!scopeRef.current) {
      setOfflineDrafts(next);
      offlineSaveFailed.current = !saveOffline(next);
    }
    widgetsRef.current = next;
    renderWidgets(next);
  }, []);
  const [pendingCount, setPendingCount] = useState(0);
  const queueRef = useRef<RoomQueue | null>(null);
  const selectedRef = useRef<string | null>(null);
  const reconnectRef = useRef<() => void>(() => {});
  const autoSave = useRef(new AutoSave());
  const writes = useRef(new Map<string, Promise<boolean>>());
  const [sessionEpoch, setSessionEpoch] = useState(0);

  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [peers, setPeers] = useState<PeerInfo[]>([]);
  const cursorPeers = useMemo(() => peers.filter(p => p.hasCursor), [peers]);
  const [presenceSession, setPresenceSession] = useState<string | null>(null);
  const [scrollPresences, setScrollPresences] = useState<WidgetScrollPresence[]>(
    []
  );
  const [followingPeerId, setFollowingPeerId] = useState<string | null>(null);
  const [tool, setTool] = useState<CanvasTool>("select");
  const [brushColor, setBrushColor] = useState<string>("#569cd6");
  const [brushWidth10, setBrushWidth10] = useState<number>(50);
  const [hasDrawing, setHasDrawing] = useState<boolean>(false);
  const [canUndoDrawing, setCanUndoDrawing] = useState<boolean>(false);
  const [spacePressed, setSpacePressed] = useState(false);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [paletteInitialQuery, setPaletteInitialQuery] = useState("");
  const [filePickerOpen, setFilePickerOpen] = useState(false);
  const [chatOpen, setChatOpen] = useState(false);
  const [editingName, setEditingName] = useState(false);
  const [chatMessages, setChatMessages] = useState<RoomChatMessage[]>([]);
  const [unreadChatCount, setUnreadChatCount] = useState(0);
  const [contentFontSize, setContentFontSize] = useState<number>(() => {
    try {
      const saved = Number(window.localStorage.getItem("tcanvas.fontSize"));
      if (saved >= 12 && saved <= 24) return saved;
    } catch {
      // Ignore storage error
    }
    return 15;
  });
  const [isDraggingFile, setIsDraggingFile] = useState(false);
  const [toast, setToast] = useState<string | null>(null);
  const [shellGate, setShellGate] = useState<ShellPermissionRequest | null>(
    null
  );
  const [externalScrollTargets, setExternalScrollTargets] = useState<
    Record<string, { ratio: number; seq: number }>
  >({});

  const [room, setRoom] = useState<RoomInfo>(() => ({
    nodeId: "",
    userName: "",
    token: "",
    lanIp: "127.0.0.1",
    tcpPort: 0,
    osKind: "",
    webBind: "",
    webPort: 0,
    isGuest: false,
    workspaceDir: "",
    isTauriRuntime: isTauriRuntime(),
    isRustConnected: false,
    autoSaveLocal: false,
    roomFile: "",
    recentRooms: [],
  }));

  const [viewport, setViewport] = useState(() => ({
    w: typeof window !== "undefined" ? window.innerWidth : 1440,
    h: typeof window !== "undefined" ? window.innerHeight : 900,
  }));

  const worldRef = useRef<HTMLDivElement | null>(null);
  const gridRef = useRef<HTMLDivElement | null>(null);
  const pixelsRef = useRef<Map<string, RustCanvasPixel>>(new Map());
  const strokesRef = useRef<Map<string, RustVectorStroke>>(new Map());
  const activeStrokeRef = useRef<RustVectorStroke | null>(null);
  const undoStrokeIdsRef = useRef<string[]>([]);
  const drawCanvasRef = useRef<DrawCanvas>(() => {});
  const pendingPixelsRef = useRef<Map<string, RustCanvasPixel>>(new Map());
  const pixelFlushTimerRef = useRef<number | null>(null);
  const erasingRef = useRef<boolean>(false);
  const drawingQueue = useRef<DrawingQueue | null>(null);
  selectedRef.current = selectedId;

  const roomRef = useRef<RoomInfo>(room);
  roomRef.current = room;

  const { camera, cameraRef, animateTo, setImmediate, zoomAtPoint } =
    useSmoothCamera({
      initial: { x: 40, y: 20, zoom: 1 },
      worldRef,
      gridRef,
      onUserInteract: () => {
        setFollowingPeerId((prev) => (prev ? null : prev));
      },
      onCameraRender: () => {
        drawCanvasRef.current();
      },
    });

  const panDragRef = useRef<{
    startX: number;
    startY: number;
    origCamX: number;
    origCamY: number;
  } | null>(null);

  const toastTimerRef = useRef<number | null>(null);
  const nextZRef = useRef<number>(10);
  const [presenceThrottle] = useState(() => new PresenceThrottle());
  const followingPeerIdRef = useRef<string | null>(null);
  followingPeerIdRef.current = followingPeerId;
  // Anti-wobble guards: local scroll baton (450ms) + remote scroll change tracking + follow camera deadzone
  const lastLocalScrollAtRef = useRef<Record<string, number>>({});
  const lastRemoteScrollRef = useRef<Record<string, WidgetScrollPresence>>({});
  const scrollPresencesRef = useRef(scrollPresences);
  scrollPresencesRef.current = scrollPresences;
  const lastFollowedCamRef = useRef<{ cx: number; cy: number; zoom: number } | null>(null);

  const applyRemoteScroll = useCallback((badge: WidgetScrollPresence, force = false) => {
    const {peerId, widgetId, scrollRatio} = badge;
    const target = widgetsRef.current.find(w => w.id === widgetId);
    if (!target || (!force && !target.syncScroll && followingPeerIdRef.current !== peerId)) return;
    if (!force && !shouldSyncScroll(
      lastRemoteScrollRef.current[peerId], badge, lastLocalScrollAtRef.current[widgetId], performance.now(),
    )) return;
    // Ignored updates must not suppress the next packet after the local scroll guard expires.
    lastRemoteScrollRef.current[peerId] = badge;
    setExternalScrollTargets(prev => ({
      ...prev,
      [widgetId]: {ratio: scrollRatio, seq: (prev[widgetId]?.seq ?? 0) + 1},
    }));
  }, []);

  const notify = useCallback((message: string) => {
    setToast(message);
    if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
    toastTimerRef.current = window.setTimeout(() => setToast(null), 2400);
  }, []);

  const selfColor = useMemo(
    () => deterministicPeerColor(room.nodeId || "self"),
    [room.nodeId]
  );

  // Track viewport size
  useEffect(() => {
    const onResize = () =>
      setViewport({ w: window.innerWidth, h: window.innerHeight });
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);

  // Sync user-adjustable content font size (Shell / Markdown / Code) to CSS variables & localStorage
  useEffect(() => {
    const root = document.documentElement.style;
    root.setProperty("--tcanvas-font-size", `${contentFontSize + 0.5}px`);
    root.setProperty("--tcanvas-code-size", `${Math.max(12, contentFontSize - 0.5)}px`);
    root.setProperty("--tcanvas-term-size", `${contentFontSize}px`);
    try {
      window.localStorage.setItem("tcanvas.fontSize", String(contentFontSize));
    } catch {
      // Ignore storage error
    }
  }, [contentFontSize]);

  // Hydrate 100% real state from Rust `tcanvas-desktop` + subscribe to single StrictMode-safe SSE stream
  const sseCleanupRef = useRef<(() => void) | null>(null);
  const connectSeqRef = useRef<number>(0);
  const connectingRef = useRef(false);
  const chatOpenRef = useRef<boolean>(false);
  chatOpenRef.current = chatOpen;

  const stopDrawing = useCallback(() => {
    const queue = drawingQueue.current;
    if (queue?.hasPending || pendingPixelsRef.current.size || activeStrokeRef.current) {
      notify(tRef.current.toastDrawingFailed);
    }
    queue?.close();
    drawingQueue.current = null;
    if (pixelFlushTimerRef.current !== null) window.clearTimeout(pixelFlushTimerRef.current);
    pixelFlushTimerRef.current = null;
    pendingPixelsRef.current.clear();
    activeStrokeRef.current = null;
    erasingRef.current = false;
    panDragRef.current = null;
    setHasDrawing(pixelsRef.current.size > 0 || strokesRef.current.size > 0);
    drawCanvasRef.current("preview");
  }, [notify]);

  const flushPendingPixels = useCallback(() => {
    if (pixelFlushTimerRef.current !== null) {
      window.clearTimeout(pixelFlushTimerRef.current);
      pixelFlushTimerRef.current = null;
    }
    if (pendingPixelsRef.current.size === 0) return;
    const batch = Array.from(pendingPixelsRef.current.values());
    pendingPixelsRef.current.clear();
    void drawingQueue.current?.submit(() => sendCanvasPixels(batch));
  }, []);

  const connectToBackend = useCallback(async () => {
    const seq = ++connectSeqRef.current;
    stopDrawing();
    presenceThrottle.cancel();
    setPresenceSession(null);
    sseCleanupRef.current?.();
    sseCleanupRef.current = null;

    queueRef.current?.pause();
    selectBridgeRoom();
    connectingRef.current = true;
    const full = await fetchFullState();
    // Guard against React StrictMode unmount or a newer connectToBackend call racing us!
    if (seq !== connectSeqRef.current) return;

    if (!full) {
      connectingRef.current = false;
      setPeers([]);
      setScrollPresences([]);
      setFollowingPeerId(null);
      setRoom((r) => ({ ...r, isRustConnected: false }));
      return;
    }

    const {
      status,
      widgets: rustWidgets,
      presences,
      chat_messages,
      synced_widget_ids,
    } = full;
    const profile = localRoom
      ? { isGuest: false, nodeId: status.node_id, userName: status.user_name }
      : await resolveProfile(status);
    if (seq !== connectSeqRef.current) return;
    selectBridgeRoom(status.room_token, full.file_patches);
    connectingRef.current = false;

    const scope = "tcanvas.view." + JSON.stringify([
      getBridgeBaseUrl(), status.workspace_dir, status.room_token, status.room_file,
      profile.isGuest ? profile.nodeId : "host",
    ]);
    const same = scopeRef.current === scope;
    const view: ReturnType<typeof readView> = localRoom ? {camera: localRoom.camera} : readView(scope);
    if (!same || !queueRef.current) {
      undoStrokeIdsRef.current = [];
      queueRef.current?.pause();
      autoSave.current.stop();
      scopeRef.current = scope;
      queueRef.current = new RoomQueue(localRoom ? null : scope + ".pending", setPendingCount, notify, recovered => {
        if (scopeRef.current !== scope) return;
        notify(tRef.current.toastConcurrentDraft);
        setWidgets(prev => [...prev, rustWidgetToCanvas(recovered)]);
        setSelectedId(recovered.id);
        reconnectRef.current();
      });
    }
    const queue = queueRef.current;
    queue.pause();
    const sessions = new Map(Object.entries(full.shell_sessions ?? {}));
    const fromServer = (rw: RustWidget, previous?: CanvasWidget) => {
      const widget = rustWidgetToCanvas(rw, previous);
      if (widget.type === "terminal") {
        const session = sessions.get(rw.id);
        if (session) widget.data.session = session;
      }
      return widget;
    };
    setRoom((r) => ({
      ...r,
      ...profile,
      token: status.room_token,
      lanIp: status.lan_ip || "127.0.0.1",
      tcpPort: status.tcp_port,
      osKind: status.os_kind ?? "",
      webBind: status.web_bind,
      webPort: status.web_port,
      workspaceDir: status.workspace_dir,
      roomFile: status.room_file ?? "",
      recentRooms: status.recent_rooms ?? [],
      saveError: status.save_error,
      isRustConnected: true,
      autoSaveLocal: same ? r.autoSaveLocal : Boolean(view.autoSave),
    }));

    setChatMessages(
      (chat_messages ?? []).map((m) => ({
        id: m.id,
        senderId: m.sender_id,
        senderName: m.sender_name,
        senderColor: m.sender_color,
        body: m.body,
        sentAtMs: m.sent_at_ms,
      }))
    );

    const syncedSet = new Set(synced_widget_ids ?? []);
    const prior = new Map((same ? widgetsRef.current : []).map(w => [w.id, w]));
    const scroll: Record<string, {ratio: number; seq: number}> = {};
    const hydratedWidgets = queue.snapshot(rustWidgets).map((rw) => {
      const cw = fromServer(rw, prior.get(rw.id));
      const prefs = view.widgets?.[cw.id];
      if (!same && prefs && isDocument(cw)) {
        if (cw.type === "markdown" && prefs.source) cw.data.viewMode = "source";
        cw.scrollRatio = prefs.scroll;
        scroll[cw.id] = {ratio: prefs.scroll, seq: 1};
      }
      if (isDocument(cw) && cw.data.file.roomPath && !cw.data.file.fileHandle && !cw.data.file.isLocalOwner) {
        const binding = cw.data.file;
        void verifyMount(scope, cw).then(baseline => {
          if (seq !== connectSeqRef.current) return;
          setWidgets(prev => prev.map(w => {
            if (!isDocument(w) || w.id !== cw.id ||
                w.data.file.roomPath !== binding.roomPath || w.data.file.fileHandle ||
                (w.data.file !== binding && w.data.file.isLocalOwner)) return w;
            const file = baseline === null
              ? { ...w.data.file, isLocalOwner: false, saveState: "unverified" as const }
              : { ...w.data.file, isLocalOwner: true, savedSnapshot: baseline,
                  saveState: w.data.content === baseline ? "synced" as const : "modified" as const };
            return w.type === "markdown"
              ? {...w, data: {...w.data, file}}
              : {...w, data: {...w.data, file}};
          }));
        });
      }
      return {...cw, syncScroll: syncedSet.has(cw.id)};
    });
    nextZRef.current = Math.max(10, ...hydratedWidgets.map((w) => w.zIndex + 1));
    if (!same) {
      setImmediate(view.camera ?? {x: 40, y: 20, zoom: 1});
      setExternalScrollTargets(scroll);
    }
    setSessionEpoch(seq);
    setWidgets(hydratedWidgets);
    const nextPixels = new Map<string, RustCanvasPixel>();
    for (const p of full.pixels ?? []) {
      if (p.color) nextPixels.set(pixelKey(p.x, p.y), p);
    }
    pixelsRef.current = nextPixels;
    const nextStrokes = new Map<string, RustVectorStroke>();
    for (const s of full.strokes ?? []) {
      nextStrokes.set(s.id, s);
    }
    strokesRef.current = nextStrokes;
    undoStrokeIdsRef.current = undoStrokeIdsRef.current.filter((id) =>
      nextStrokes.has(id)
    );
    setCanUndoDrawing(undoStrokeIdsRef.current.length > 0);
    setHasDrawing(nextPixels.size > 0 || nextStrokes.size > 0);
    drawCanvasRef.current();
    const selected = same ? selectedRef.current : view.selectedId;
    setSelectedId(hydratedWidgets.some(w => w.id === selected) ? selected ?? null :
      hydratedWidgets.at(-1)?.id ?? null);

    const hydratePeers = (nodes: typeof status.peers, active: typeof presences) => {
      const snapshot = participantSnapshot(profile.nodeId, nodes, active, tRef.current.peerOnlineLan);
      setPeers(snapshot.peers);
      setScrollPresences(snapshot.scroll);
      setFollowingPeerId(id => snapshot.peers.some(p => p.id === id && p.hasCursor) ? id : null);
      lastRemoteScrollRef.current = {};
      lastFollowedCamRef.current = null;
    };
    hydratePeers(status.peers, presences);

    sseCleanupRef.current = subscribeRustEvents(
      (ev) => {
        if (seq !== connectSeqRef.current) return;
        if (ev.type === "presence_session") {
          // A different process (and room) may now be listening on the same port.
          if (ev.node_id !== status.node_id) {
            reconnectRef.current();
            return;
          }
          queue.resume();
          drawingQueue.current ??= new DrawingQueue(() => {
            notify(tRef.current.toastDrawingFailed);
            reconnectRef.current();
          });
          hydratePeers(ev.peers, ev.presences);
          presenceThrottle.cancel();
          setPresenceSession(ev.session_id);
        } else if (ev.type === "state_snapshot") {
          const prior = new Map(widgetsRef.current.map(w => [w.id, w]));
          const next = queue.snapshot(ev.widgets).map(rw => fromServer(rw, prior.get(rw.id)));
          nextZRef.current = Math.max(nextZRef.current, ...next.map(w => w.zIndex + 1));
          setWidgets(next);
          if (ev.pixels) {
            const nextPixels = new Map<string, RustCanvasPixel>();
            for (const p of ev.pixels) {
              if (p.color) nextPixels.set(pixelKey(p.x, p.y), p);
            }
            pixelsRef.current = nextPixels;
          }
          if (ev.strokes) {
            const nextStrokes = new Map<string, RustVectorStroke>();
            for (const s of ev.strokes) {
              nextStrokes.set(s.id, s);
            }
            strokesRef.current = nextStrokes;
            undoStrokeIdsRef.current = undoStrokeIdsRef.current.filter((id) =>
              nextStrokes.has(id)
            );
            setCanUndoDrawing(undoStrokeIdsRef.current.length > 0);
          }
          if (ev.pixels || ev.strokes) {
            setHasDrawing(
              pixelsRef.current.size > 0 || strokesRef.current.size > 0
            );
            drawCanvasRef.current();
          }
        } else if (ev.type === "pixels_updated") {
          const map = pixelsRef.current;
          for (const p of ev.pixels) {
            const key = pixelKey(p.x, p.y);
            if (p.color) {
              map.set(key, p);
            } else {
              map.delete(key);
            }
          }
          setHasDrawing(map.size > 0 || strokesRef.current.size > 0);
          drawCanvasRef.current({ pixels: ev.pixels });
        } else if (ev.type === "stroke_upsert") {
          strokesRef.current.set(ev.stroke.id, ev.stroke);
          setHasDrawing(
            pixelsRef.current.size > 0 || strokesRef.current.size > 0
          );
          drawCanvasRef.current({ strokeIds: [ev.stroke.id] });
        } else if (ev.type === "stroke_delete") {
          strokesRef.current.delete(ev.id);
          undoStrokeIdsRef.current = undoStrokeIdsRef.current.filter(
            (id) => id !== ev.id
          );
          setCanUndoDrawing(undoStrokeIdsRef.current.length > 0);
          setHasDrawing(
            pixelsRef.current.size > 0 || strokesRef.current.size > 0
          );
          drawCanvasRef.current({ strokeIds: [ev.id] });
        } else if (ev.type === "widget_patch") {
          const kind = queue.patch(ev);
          if (kind === undefined) {
            reconnectRef.current();
            return;
          }
          if (kind) setWidgets(prev => prev.map(w => w.id === ev.id ? updateWidgetContent(w, kind) : w));
        } else if (ev.type === "widget_upsert") {
          const incoming = queue.incoming(ev.widget);
          if (!incoming) return;
          nextZRef.current = Math.max(nextZRef.current, incoming.z_index + 1);
          setWidgets(prev => {
            const i = prev.findIndex(w => w.id === incoming.id);
            const converted = fromServer(incoming, prev[i]);
            return i < 0 ? [...prev, converted] : prev.map((w,j) => i === j ? converted : w);
          });
        } else if (ev.type === "room_save") {
          setRoom(r => ({...r, saveError: ev.ok ? null : ev.error ?? tRef.current.toastRoomSaveFailed}));
          notify(ev.ok ? tRef.current.toastRoomSavedAgain : tRef.current.toastRoomSaveRetrying);
        } else if (ev.type === "shell_status") {
          sessions.set(ev.widget_id, ev);
          setWidgets(prev => prev.map(w => w.id === ev.widget_id && w.type === "terminal"
            ? {...w, data: {...w.data, session: ev}} : w));
        } else if (ev.type === "widget_move_resize") {
          nextZRef.current = Math.max(nextZRef.current, ev.z_index + 1);
          if (queue.layoutOverlay(ev)) return;
          setWidgets((prev) =>
            prev.map((w) =>
              w.id === ev.id
                ? {
                    ...w,
                    x: ev.x,
                    y: ev.y,
                    width: Math.max(240, ev.width),
                    height: Math.max(160, ev.height),
                    zIndex: ev.z_index,
                  }
                : w
            )
          );
        } else if (ev.type === "widget_delete") {
          queue.deleted(ev.id);
          sessions.delete(ev.id);
          rememberMount(scope, ev.id, null);
          setSelectedId(id => id === ev.id ? null : id);
          setWidgets((prev) => prev.filter((w) => w.id !== ev.id));
        } else if (ev.type === "pty_raw") {
          emitPtyRawBytes(ev.widget_id, decodeBase64ToBytes(ev.data_b64), ev.session_id, ev.history);
        } else if (ev.type === "comment_added") {
          const uiComment = rustCommentToUi(ev.comment);
          setWidgets((prev) =>
            prev.map((w) => {
              if (w.id !== ev.widget_id) return w;
              if (w.comments.some((c) => c.id === uiComment.id)) return w;
              const comments = [...w.comments, uiComment];
              comments.sort((a,b) => a.createdAtMs - b.createdAtMs || a.id.localeCompare(b.id));
              return { ...w, comments };
            })
          );
        } else if (ev.type === "comment_resolved") {
          setWidgets((prev) =>
            prev.map((w) =>
              w.id === ev.widget_id
                ? {
                    ...w,
                    comments: w.comments.map((c) =>
                      c.id === ev.comment_id
                        ? { ...c, resolved: ev.resolved }
                        : c
                    ),
                  }
                : w
            )
          );
        } else if (ev.type === "chat_message") {
          const incoming: RoomChatMessage = {
            id: ev.message.id,
            senderId: ev.message.sender_id,
            senderName: ev.message.sender_name,
            senderColor: ev.message.sender_color,
            body: ev.message.body,
            sentAtMs: ev.message.sent_at_ms,
          };
          setChatMessages((prev) =>
            prev.some((m) => m.id === incoming.id) ? prev : [...prev, incoming]
          );
          if (!chatOpenRef.current && incoming.senderId !== roomRef.current.nodeId) {
            setUnreadChatCount((n) => n + 1);
          }
        } else if (ev.type === "pty_output" || ev.type === "pty_patch") {
          setWidgets((prev) =>
            prev.map((w) =>
              w.id === ev.widget_id && w.type === "terminal"
                ? {
                    ...w,
                    data: {
                      ...w.data,
                      lines: ev.type === "pty_output"
                        ? linesToTerminalLines(ev.widget_id, ev.lines)
                        : patchTerminalLines(w.id, w.data.lines, ev.from, ev.to, ev.lines),
                    },
                  }
                : w
            )
          );
        } else if (ev.type === "name_changed") {
          if (ev.node_id === profile.nodeId) {
            setRoom((r) => ({ ...r, userName: ev.user_name }));
          } else {
            setPeers((prev) => prev.map((p) => p.id === ev.node_id
              ? { ...p, name: ev.user_name, initials: Array.from(ev.user_name)[0].toUpperCase() }
              : p));
          }
        } else if (ev.type === "peer_connected") {
          setPeers(prev => prev.some(p => p.id === ev.node_id) ? prev : [
            ...prev, peerInfo(ev.node_id, ev.user_name, tRef.current.peerJoined),
          ]);
          notify(tRef.current.toastPeerJoined(ev.user_name));
        } else if (ev.type === "peer_disconnected") {
          delete lastRemoteScrollRef.current[ev.node_id];
          if (followingPeerIdRef.current === ev.node_id) {
            followingPeerIdRef.current = null;
            lastFollowedCamRef.current = null;
          }
          setPeers((prev) => prev.filter((p) => p.id !== ev.node_id));
          setScrollPresences((prev) =>
            prev.filter((sp) => sp.peerId !== ev.node_id)
          );
          setFollowingPeerId((id) => id === ev.node_id ? null : id);
        } else if (ev.type === "widget_sync_mode") {
          setWidgets((prev) =>
            prev.map((w) =>
              w.id === ev.widget_id ? { ...w, syncScroll: ev.enabled } : w
            )
          );
          const target = widgetsRef.current.find((w) => w.id === ev.widget_id);
          if (ev.by_name !== roomRef.current.userName) {
            const source = scrollPresencesRef.current.find(p =>
              p.widgetId === ev.widget_id && p.peerName === ev.by_name);
            if (ev.enabled && source) {
              delete lastRemoteScrollRef.current[source.peerId];
              applyRemoteScroll(source);
            }
            notify(
              ev.enabled
                ? tRef.current.toastSyncScrollOnPeer(ev.by_name, target?.title ?? "")
                : tRef.current.toastSyncScrollOffPeer(ev.by_name, target?.title ?? "")
            );
          }
        } else if (ev.type === "viewport_presence") {
          const p = ev.presence;
          if (p.node_id === profile.nodeId) return;
          const updated = peerInfo(p.node_id, p.user_name, tRef.current.peerActive, p);
          const peerZoom = updated.viewZoom;
          setPeers(prev => prev.some(x => x.id === p.node_id)
            ? prev.map(x => x.id === p.node_id ? updated : x)
            : [...prev, updated]);

          const isFollowingThisPeer = followingPeerIdRef.current === p.node_id;

          // Follow Mode: glide canvas camera ONLY when peer's viewport actually changed (> 2px deadzone)
          if (
            isFollowingThisPeer &&
            peerZoom !== undefined &&
            p.view_cx !== undefined &&
            p.view_cy !== undefined
          ) {
            const prevCam = lastFollowedCamRef.current;
            const camMoved =
              !prevCam ||
              Math.abs(prevCam.cx - p.view_cx) > 2 ||
              Math.abs(prevCam.cy - p.view_cy) > 2 ||
              Math.abs(prevCam.zoom - peerZoom) > 0.004;
            if (camMoved) {
              lastFollowedCamRef.current = {
                cx: p.view_cx,
                cy: p.view_cy,
                zoom: peerZoom,
              };
              animateTo(
                {
                  zoom: peerZoom,
                  x: window.innerWidth / 2 - p.view_cx * peerZoom,
                  y: window.innerHeight / 2 - p.view_cy * peerZoom,
                },
                14
              );
            }
          }

          const badge = scrollPresence(p);
          setScrollPresences(prev => {
            const old = prev.find(sp => sp.peerId === p.node_id);
            if (!badge && !old) return prev;
            if (badge && old && old.widgetId === badge.widgetId && old.scrollRatio === badge.scrollRatio &&
                old.label === badge.label && old.color === badge.color && old.peerName === badge.peerName) return prev;
            const rest = prev.filter(sp => sp.peerId !== p.node_id);
            return badge ? [...rest, badge] : rest;
          });
          if (badge) applyRemoteScroll(badge);
          else delete lastRemoteScrollRef.current[p.node_id];
        } else if (ev.type === "shell_permission_request") {
          setShellGate({
            id: ev.widget_id,
            requesterId: ev.requester_id,
            requesterName: ev.requester_name,
            requesterColor: deterministicPeerColor(ev.requester_id),
            commandHint: ":new shell @host",
          });
        } else if (ev.type === "shell_permission_decision") {
          notify(
            ev.allowed
              ? tRef.current.toastShellApproved(ev.host_name)
              : tRef.current.toastShellDenied(ev.host_name)
          );
        }
      },
      () => {
        if (seq !== connectSeqRef.current) return;
        // Native EventSource retries the old URL without validating the room.
        // Reconnect only through /api/state so old drafts stay in their room.
        stopDrawing();
        sseCleanupRef.current?.();
        sseCleanupRef.current = null;
        presenceThrottle.cancel();
        selectBridgeRoom();
        setPresenceSession(null);
        setPeers([]);
        setScrollPresences([]);
        setFollowingPeerId(null);
        queue.pause();
        setRoom((r) => ({ ...r, isRustConnected: false }));
      },
      () => {
        if (seq === connectSeqRef.current) presenceThrottle.heartbeat();
      },
      full.event_ticket
    );
  }, [animateTo, applyRemoteScroll, cameraRef, notify, presenceThrottle, setWidgets, setImmediate, stopDrawing]);

  useEffect(() => {
    void connectToBackend();
    // Close on actual navigation, never on a tab switch or a cancelled unload.
    const close = () => {
      connectSeqRef.current += 1;
      presenceThrottle.cancel();
      sseCleanupRef.current?.();
      sseCleanupRef.current = null;
    };
    const restore = (event: PageTransitionEvent) => {
      if (event.persisted) void connectToBackend();
    };
    window.addEventListener("pagehide", close);
    window.addEventListener("pageshow", restore);
    return () => {
      window.removeEventListener("pagehide", close);
      window.removeEventListener("pageshow", restore);
      close();
      drawingQueue.current?.close();
      drawingQueue.current = null;
      if (pixelFlushTimerRef.current !== null) window.clearTimeout(pixelFlushTimerRef.current);
      queueRef.current?.pause();
    };
  }, [connectToBackend, presenceThrottle]);

  // Auto-retry connecting every 2.5s if backend starts slightly after frontend
  useEffect(() => {
    if (room.isRustConnected) return;
    const timer = window.setInterval(() => {
      if (!connectingRef.current) void connectToBackend();
    }, 2500);
    return () => window.clearInterval(timer);
  }, [room.isRustConnected, connectToBackend]);

  // Throttled ephemeral presence broadcast (cursor + camera viewport + active widget + scroll ratio)
  const lastCursorWorldRef = useRef<{ x: number; y: number }>({ x: 300, y: 240 });

  const emitPresence = useCallback(
    (
      worldX: number,
      worldY: number,
      activeWidgetId: string | null,
      scrollRatio: number,
      topLine: number,
      force = false,
      idle = false,
    ) => {
      if (!presenceSession || !roomRef.current.isRustConnected || !roomRef.current.userName) return;
      lastCursorWorldRef.current = { x: worldX, y: worldY };
      const c = cameraRef.current;
      const viewCx = Math.round((window.innerWidth / 2 - c.x) / c.zoom);
      const viewCy = Math.round((window.innerHeight / 2 - c.y) / c.zoom);
      const viewZoomPermille = Math.max(200, Math.min(3000, Math.round(c.zoom * 1000)));
      const label = `${roomRef.current.userName} · L${Math.max(1, topLine)}`;

      presenceThrottle.post((seq, heartbeat) => void broadcastRustPresence({
        session_id: presenceSession,
        seq,
        idle: heartbeat || idle || document.hidden || !document.hasFocus(),
        guest: guestAuthor(roomRef.current),
        color: selfColor,
        world_x: Math.round(worldX),
        world_y: Math.round(worldY),
        view_cx: viewCx,
        view_cy: viewCy,
        view_zoom_permille: viewZoomPermille,
        active_widget_id: activeWidgetId,
        scroll_permille: Math.round(Math.max(0, Math.min(1, scrollRatio)) * 10000),
        top_line: Math.max(1, topLine),
        label,
      }), force);
    },
    [cameraRef, selfColor, presenceSession, presenceThrottle]
  );

  // Track pointer globally across the entire window so cursors stay live even over widgets/editors
  useEffect(() => {
    const onWinPointerMove = (e: PointerEvent) => {
      if (!roomRef.current.isRustConnected) return;
      const c = cameraRef.current;
      const wx = (e.clientX - c.x) / c.zoom;
      const wy = (e.clientY - c.y) / c.zoom;
      const active = widgetsRef.current.find((w) => w.id === selectedId);
      emitPresence(
        wx,
        wy,
        active?.id ?? null,
        active?.scrollRatio ?? 0,
        active?.topLine ?? 1
      );
    };
    window.addEventListener("pointermove", onWinPointerMove, { passive: true });
    return () => window.removeEventListener("pointermove", onWinPointerMove);
  }, [cameraRef, selectedId, emitPresence]);

  // Broadcast camera pan/zoom changes so teammates following us glide along smoothly!
  useEffect(() => {
    if (!room.isRustConnected || followingPeerId) return;
    const active = widgetsRef.current.find((w) => w.id === selectedId);
    emitPresence(
      lastCursorWorldRef.current.x,
      lastCursorWorldRef.current.y,
      active?.id ?? null,
      active?.scrollRatio ?? 0,
      active?.topLine ?? 1
    );
  }, [camera.x, camera.y, camera.zoom, room.isRustConnected, room.userName, followingPeerId, selectedId, emitPresence]);

  // Republish on resume, including after a freeze that paused SSE dispatch.
  useEffect(() => {
    if (!presenceSession || !room.userName || !room.isRustConnected) return;
    const refresh = (idle = false) => {
      const active = widgetsRef.current.find((w) => w.id === selectedRef.current);
      const { x, y } = lastCursorWorldRef.current;
      emitPresence(x, y, active?.id ?? null, active?.scrollRatio ?? 0, active?.topLine ?? 1, true, idle);
    };
    const onFocus = () => { if (!document.hidden) refresh(); };
    window.addEventListener("focus", onFocus);
    window.addEventListener("online", onFocus);
    document.addEventListener("visibilitychange", onFocus);
    if (presenceThrottle.elapsed >= 45) refresh();
    // Older bridges only send SSE comments and need the original idle refresh.
    const timer = window.setInterval(() => {
      if (presenceThrottle.elapsed >= 9000) refresh(true);
    }, 10000);
    return () => {
      window.clearInterval(timer);
      window.removeEventListener("focus", onFocus);
      window.removeEventListener("online", onFocus);
      document.removeEventListener("visibilitychange", onFocus);
    };
  }, [presenceSession, presenceThrottle, room.userName, room.isRustConnected, emitPresence]);

  reconnectRef.current = () => void connectToBackend();

  useEffect(() => {
    if (localRoom) return;
    const persist = () => saveView(scopeRef.current, cameraRef.current, selectedRef.current,
      roomRef.current.autoSaveLocal, widgetsRef.current);
    const timer = window.setInterval(persist, 800);
    const leave = () => {
      persist();
      flushPendingPixels();
      void queueRef.current?.flush();
    };
    const warn = (event: BeforeUnloadEvent) => {
      if (queueRef.current?.hasPending || writes.current.size || roomRef.current.saveError || offlineSaveFailed.current ||
          drawingQueue.current?.hasPending || pendingPixelsRef.current.size || activeStrokeRef.current) {
        leave();
        event.preventDefault();
        event.returnValue = true;
      }
    };
    const hidden = () => { if (document.hidden) leave(); };
    document.addEventListener("visibilitychange", hidden);
    window.addEventListener("beforeunload", warn);
    window.addEventListener("pagehide", leave);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", hidden);
      window.removeEventListener("beforeunload", warn);
      window.removeEventListener("pagehide", leave);
      autoSave.current.stop();
    };
  }, [cameraRef, flushPendingPixels]);

  const syncMoveResize = useCallback((w: CanvasWidget) => queueRef.current?.move(w), []);
  const syncWidgetUpsert = useCallback((w: CanvasWidget) => queueRef.current?.edit(w), []);

  const bringToFront = useCallback(
    (id: string) => {
      setSelectedId(id);
      nextZRef.current += 1;
      const z = nextZRef.current;
      setWidgets((prev) =>
        prev.map((w) => {
          if (w.id !== id) return w;
          const updated = { ...w, zIndex: z };
          syncMoveResize(updated);
          return updated;
        })
      );
    },
    [syncMoveResize]
  );

  const viewportCenterWorld = useCallback((): { x: number; y: number } => {
    const c = cameraRef.current;
    return {
      x: Math.round((viewport.w / 2 - c.x) / c.zoom),
      y: Math.round((viewport.h / 2 - c.y) / c.zoom),
    };
  }, [cameraRef, viewport]);

  const panToWorldPoint = useCallback(
    (wx: number, wy: number, targetZoom?: number) => {
      const z = targetZoom ?? cameraRef.current.zoom;
      animateTo(
        {
          zoom: z,
          x: viewport.w / 2 - wx * z,
          y: viewport.h / 2 - wy * z,
        },
        13
      );
    },
    [cameraRef, viewport, animateTo]
  );

  const handleToggleFollow = useCallback(
    (peerId: string | null) => {
      setFollowingPeerId(peerId);
      lastFollowedCamRef.current = null;
      if (!peerId) return;
      const peer = peers.find((p) => p.id === peerId);
      if (!peer) return;
      const badge = scrollPresencesRef.current.find(p => p.peerId === peerId);
      if (badge) applyRemoteScroll(badge, true);
      if (peer.viewCx !== undefined && peer.viewCy !== undefined) {
        panToWorldPoint(peer.viewCx, peer.viewCy, peer.viewZoom);
      } else {
        const targetWidget = widgetsRef.current.find(
          (w) => w.id === peer.activeWidgetId
        );
        if (targetWidget) {
          panToWorldPoint(
            targetWidget.x + targetWidget.width / 2,
            targetWidget.y + targetWidget.height / 2
          );
          bringToFront(targetWidget.id);
        } else if (peer.hasCursor) {
          panToWorldPoint(peer.worldX, peer.worldY);
        }
      }
      notify(tRef.current.toastFollowing(peer.name));
    },
    [peers, panToWorldPoint, bringToFront, notify, applyRemoteScroll]
  );

  const handleSaveWidgetLocal = useCallback(
    async (widgetId: string | null, forceSaveAs = false): Promise<boolean> => {
      if (!widgetId) return false;
      const active = writes.current.get(widgetId);
      if (active) {
        if (!await active) return false;
        const current = widgetsRef.current.find(w => w.id === widgetId);
        if (current && isDocument(current) && current.data.file.saveState === "synced" && !forceSaveAs) return true;
        return handleSaveWidgetLocal(widgetId, forceSaveAs);
      }
      const target = widgetsRef.current.find(w => w.id === widgetId);
      if (!target || !isDocument(target)) return false;
      autoSave.current.clear(widgetId);
      const {file, content} = target.data;
      const scope = scopeRef.current;
      const save = async () => {
        const result = await saveLocalFile(file, content, forceSaveAs || !file.isLocalOwner);
        if (scopeRef.current !== scope) return false;
        notify(result.message);
        if (result.downloaded || (forceSaveAs && file.isLocalOwner)) return result.ok;
        if (result.ok && result.fileHandle) rememberMount(scope, widgetId, null);
        setWidgets(prev => prev.map(w => {
          if (w.id !== widgetId || !isDocument(w) || w.data.file.roomPath !== file.roomPath) return w;
          const next = result.ok
            ? acknowledgeFile(w.data.file, content, w.data.content, result.path, result.fileHandle)
            : {...w.data.file, autoWrite: false};
          return w.type === "markdown"
            ? {...w, data: {...w.data, file: next}}
            : {...w, data: {...w.data, file: next}};
        }));
        return result.ok;
      };
      const task = save();
      writes.current.set(widgetId, task);
      try {
        return await task;
      } finally {
        writes.current.delete(widgetId);
      }
    },
    [notify, setWidgets]
  );

  const handleSaveAllModified = useCallback(async () => {
    const queue = queueRef.current;
    const drawing = drawingQueue.current;
    const dirty = widgetsRef.current.filter(w => isDocument(w) && w.data.file.isLocalOwner &&
      w.data.file.saveState === "modified");
    const files = await Promise.all(dirty.map(w => handleSaveWidgetLocal(w.id)));
    flushPendingPixels();
    if (!queue || !await queue.flush() || !drawing || !await drawing.flush() ||
        drawing !== drawingQueue.current || queue !== queueRef.current || activeStrokeRef.current ||
        pendingPixelsRef.current.size) {
      notify(tRef.current.toastSyncPending);
      return;
    }
    if (!await forceSaveRoom()) {
      notify(tRef.current.toastRoomSaveFailed);
    } else {
      notify(files.every(Boolean) ? tRef.current.toastSavedAll : tRef.current.toastSavedPartial);
    }
  }, [handleSaveWidgetLocal, notify, flushPendingPixels]);

  const handleUndoDrawing = useCallback(() => {
    const queue = drawingQueue.current;
    if (!queue) return notify(tRef.current.toastDrawingOffline);
    const lastId = undoStrokeIdsRef.current.pop();
    setCanUndoDrawing(undoStrokeIdsRef.current.length > 0);
    if (lastId && strokesRef.current.delete(lastId)) {
      setHasDrawing(pixelsRef.current.size > 0 || strokesRef.current.size > 0);
      drawCanvasRef.current({ strokeIds: [lastId] });
      void queue.submit(() => deleteCanvasStroke(lastId));
    }
  }, [notify]);

  useEffect(() => {
    if (!room.autoSaveLocal || !room.isRustConnected) autoSave.current.stop();
    else autoSave.current.update(widgets, id => void handleSaveWidgetLocal(id));
  }, [room.autoSaveLocal, room.isRustConnected, widgets, handleSaveWidgetLocal]);

  const editDocument = (id: string, content: string) => {
    setWidgets(prev => prev.map(w => {
      if (w.id !== id || !isDocument(w) || w.data.content === content) return w;
      const file = editBinding(w.data.file, content);
      const updated = w.type === "markdown"
        ? {...w, data: {...w.data, file, content}}
        : {...w, data: {...w.data, file, content}};
      syncWidgetUpsert(updated);
      return updated;
    }));
  };

  const spawnWidgetFromFile = useCallback(
    async (opened: OpenedLocalFile, dropWorld?: { x: number; y: number }) => {
      const center = dropWorld ?? viewportCenterWorld();
      const {kind, content, path, fileHandle} = opened;
      const width = kind === "image" ? 380 : kind === "markdown" ? 495 : 520;
      const height = kind === "image" ? 280 : kind === "markdown" ? 350 : 360;
      const roomPath = opened.workspace ? path : null;
      const widget = rustWidgetToCanvas({
        id: generateUuid(),
        x: Math.round(center.x - width / 2), y: Math.round(center.y - height / 2),
        width, height, z_index: ++nextZRef.current, updated_ts: 0, updated_by: "",
        kind: kind === "image"
          ? {Image: {title: opened.name, filename: opened.name, data_url: opened.dataUrl ?? "", pins: []}}
          : kind === "markdown"
            ? {Text: {title: path, file_path: roomPath, lines: content.split("\n"), cursor_row: 0, cursor_col: 0}}
            : {Code: {title: path, language: opened.language, file_path: roomPath, lines: content.split("\n"), pinned_range: null}},
      });
      if (isDocument(widget) && (roomPath || fileHandle)) {
        widget.data.file = acknowledgeFile(widget.data.file, content, content, path, fileHandle);
        if (roomPath) rememberMount(scopeRef.current, widget.id, roomPath);
      }
      setWidgets(prev => [...prev, widget]);
      setSelectedId(widget.id);
      syncWidgetUpsert(widget);
      if (!queueRef.current) {
        notify(
          offlineSaveFailed.current
            ? tRef.current.toastOfflineCacheFailed
            : tRef.current.toastOfflineDraftSaved
        );
      }
    },
    [viewportCenterWorld, notify, setWidgets, syncWidgetUpsert]
  );

  const handleMountWorkspacePath = useCallback(
    async (relPath: string) => {
      const read = await readWorkspaceFile(relPath);
      if (!read) {
        notify(tRef.current.toastCannotReadFile(relPath));
        return;
      }
      const kind = classifyFileKind(relPath);
      await spawnWidgetFromFile({
        name: relPath.split("/").pop() || relPath,
        path: read.path,
        workspace: true,
        content: read.content,
        kind: kind === "image" ? "code" : kind,
        language: detectLanguageFromFilename(relPath),
      });
    },
    [spawnWidgetFromFile, notify]
  );

  const createTerminal = useCallback(
    async (titleOverride?: string) => {
      const center = viewportCenterWorld();
      const x = Math.round(center.x - 270 + (Math.random() * 36 - 18));
      const y = Math.round(center.y - 160 + (Math.random() * 36 - 18));
      const title =
        titleOverride ?? `shell · @${roomRef.current.isGuest ? "host" : roomRef.current.userName || "local"}`;

      const spawned = await spawnRustPty({
        title,
        x,
        y,
        width: 640,
        height: 380,
        rows: 24,
        cols: 84,
      });
      if (!spawned) {
        notify(tRef.current.toastStartBackendForPty);
        return;
      }
      const w = rustWidgetToCanvas(spawned);
      setWidgets((prev) => {
        if (prev.some((item) => item.id === w.id)) return prev;
        return [...prev, w];
      });
      setSelectedId(w.id);
    },
    [viewportCenterWorld, notify]
  );

  const createMarkdown = useCallback(
    async (titleOverride?: string) => {
      const center = viewportCenterWorld();

      const title = titleOverride?.trim() || (localRoom ? "untitled.md" : "notes.md");
      const initial = localRoom ? "# 新笔记\n\n" : `# ${title.replace(/\.md$/i, "")}\n\n| Item | Owner | Status |\n| --- | --- | --- |\n| Sync | ${roomRef.current.userName} | Ready |\n\n- [ ] Add notes here (Ctrl+F aligns tables, ⌘S saves locally)\n`;
      await spawnWidgetFromFile({
        name: title, path: title, content: initial, kind: "markdown", language: "Markdown"
      }, {x: center.x + Math.random() * 36 - 18, y: center.y + Math.random() * 36 - 18});
    },
    [viewportCenterWorld, spawnWidgetFromFile]
  );

  const createCode = useCallback(async () => {
    const title = "scratch.rs";
    const content = '// Click line numbers to pin lines for teammates\npub fn main() {\n    println!("Hello from TCanvas");\n}\n';
    await spawnWidgetFromFile({name: title, path: title, content, kind: "code", language: "Rust"});
  }, [spawnWidgetFromFile]);

  const handlePickOsFile = useCallback(async () => {
    const opened = await pickOsFile();
    if (opened) {
      await spawnWidgetFromFile(opened);
    }
  }, [spawnWidgetFromFile]);

  const handleOpenFileMount = useCallback(() => {
    if (!localRoom && roomRef.current.isRustConnected) {
      setFilePickerOpen(true);
    } else {
      void handlePickOsFile();
    }
  }, [handlePickOsFile]);

  const handleDeleteWidget = useCallback((id: string) => {
    setWidgets((prev) => prev.filter((w) => w.id !== id));
    setSelectedId((cur) => (cur === id ? null : cur));
    autoSave.current.clear(id);
    rememberMount(scopeRef.current, id, null);
    queueRef.current?.remove(id);
  }, [setWidgets]);

  const handleKillAllLocalShells = useCallback(async () => {
    const killed = await killRustPty();
    notify(
      killed > 0
        ? tRef.current.toastKilledShells(killed)
        : tRef.current.toastNoLocalShells
    );
  }, [notify]);

  const handleRequestHostShell = useCallback(async () => {
    const wid = await requestHostShell();
    notify(
      wid
        ? tRef.current.toastSentHostShellReq
        : tRef.current.toastConnectBackendFirst
    );
  }, [notify]);

  const fitAllWindows = useCallback(() => {
    const list = widgetsRef.current;
    if (list.length === 0) {
      animateTo({ x: 0, y: 0, zoom: 1 }, 13);
      return;
    }
    const minX = Math.min(...list.map((w) => w.x));
    const minY = Math.min(...list.map((w) => w.y));
    const maxX = Math.max(...list.map((w) => w.x + w.width));
    const maxY = Math.max(...list.map((w) => w.y + w.height));
    const boxW = Math.max(200, maxX - minX);
    const boxH = Math.max(200, maxY - minY);
    const pad = 110;
    const scale = Math.max(
      MIN_ZOOM,
      Math.min(
        1,
        Math.min((viewport.w - pad * 2) / boxW, (viewport.h - pad * 2) / boxH)
      )
    );
    const cx = minX + boxW / 2;
    const cy = minY + boxH / 2;
    animateTo(
      {
        zoom: scale,
        x: viewport.w / 2 - cx * scale,
        y: viewport.h / 2 - cy * scale,
      },
      13
    );
    setFollowingPeerId(null);
  }, [viewport, animateTo]);

  const handleResetOrFitZoom = useCallback(() => {
    const c = cameraRef.current;
    if (Math.abs(c.zoom - 1) < 0.02) {
      fitAllWindows();
    } else {
      const cx = viewport.w / 2;
      const cy = viewport.h / 2;
      const wx = (cx - c.x) / c.zoom;
      const wy = (cy - c.y) / c.zoom;
      animateTo({ zoom: 1, x: cx - wx, y: cy - wy }, 14);
    }
  }, [cameraRef, viewport, fitAllWindows, animateTo]);

  // Execute TUI-compatible `:` commands (`:new shell`, `:new shell @host`, `:new text`, `:goto x y`, `:save`, `:kill`)
  const handleExecuteTuiCommand = useCallback(
    (raw: string): boolean => {
      const parts = raw.replace(/^:/, "").trim().split(/\s+/);
      const head = parts[0]?.toLowerCase();
      if (!head) return false;
      if (localRoom && (head === "save" || head === "open" || parts[2] === "@host")) {
        notify("体验房间不连接主机。可用底栏导入文件，或在窗口中另存副本。");
        return true;
      }

      if (head === "new") {
        const sub = parts[1]?.toLowerCase();
        if (sub === "shell") {
          if (parts[2] === "@host") {
            void handleRequestHostShell();
          } else {
            void createTerminal();
          }
          return true;
        }
        if (sub === "text" || sub === "md") {
          void createMarkdown(parts.slice(2).join(" ") || undefined);
          return true;
        }
        if (sub === "code") {
          void createCode();
          return true;
        }
      }
      if (head === "goto" && parts.length >= 3) {
        const gx = Number(parts[1]);
        const gy = Number(parts[2]);
        if (!Number.isNaN(gx) && !Number.isNaN(gy)) {
          panToWorldPoint(gx, gy);
          notify(tRef.current.toastJumpedTo(gx, gy));
          return true;
        }
      }
      if (head === "save") {
        void handleSaveAllModified();
        return true;
      }
      if (head === "kill") {
        void handleKillAllLocalShells();
        return true;
      }
      if (head === "open" && parts[1]) {
        void handleMountWorkspacePath(parts.slice(1).join(" "));
        return true;
      }
      return false;
    },
    [
      handleRequestHostShell,
      createTerminal,
      createMarkdown,
      createCode,
      panToWorldPoint,
      handleSaveAllModified,
      handleKillAllLocalShells,
      handleMountWorkspacePath,
      notify,
    ]
  );

  // Global keyboard shortcuts (Desktop + TUI muscle memory)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (document.querySelector("dialog[open]")) return;
      const target = e.target as HTMLElement | null;
      const inEditable =
        target?.tagName === "INPUT" ||
        target?.tagName === "TEXTAREA" ||
        target?.isContentEditable;

      // Emergency host shell kill switch (`Ctrl+Shift+K`)
      if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "k") {
        e.preventDefault();
        void handleKillAllLocalShells();
        return;
      }

      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteInitialQuery("");
        setPaletteOpen((v) => !v);
        return;
      }

      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        void handleSaveWidgetLocal(selectedId, false);
        return;
      }

      if (e.key === "Escape") {
        if (filePickerOpen) {
          setFilePickerOpen(false);
        } else if (paletteOpen) {
          setPaletteOpen(false);
        } else if (followingPeerId) {
          setFollowingPeerId(null);
          notify(tRef.current.toastDetachedFollow);
        }
        return;
      }

      if (inEditable) return;

      // TUI `:` command bar trigger
      if (e.key === ":") {
        e.preventDefault();
        setPaletteInitialQuery(":");
        setPaletteOpen(true);
        return;
      }

      // TUI `Tab` widget cycling
      if (e.key === "Tab" && widgetsRef.current.length > 0) {
        e.preventDefault();
        const sorted = [...widgetsRef.current].sort(
          (a, b) => a.zIndex - b.zIndex
        );
        const curIdx = sorted.findIndex((w) => w.id === selectedId);
        const next = sorted[(curIdx + 1) % sorted.length];
        if (next) bringToFront(next.id);
        return;
      }

      // TUI `Delete` / `Backspace` removes focused widget
      if (
        (e.key === "Delete" || e.key === "Backspace") &&
        selectedId
      ) {
        e.preventDefault();
        handleDeleteWidget(selectedId);
        return;
      }

      // TUI `WASD` / Arrow smooth canvas pan
      const panStep = 72;
      const c = cameraRef.current;
      if (e.key === "w" || e.key === "W" || e.key === "ArrowUp") {
        e.preventDefault();
        animateTo({ ...c, y: c.y + panStep }, 18);
        return;
      }
      if (e.key === "s" || e.key === "S" || e.key === "ArrowDown") {
        e.preventDefault();
        animateTo({ ...c, y: c.y - panStep }, 18);
        return;
      }
      if (e.key === "a" || e.key === "A" || e.key === "ArrowLeft") {
        e.preventDefault();
        animateTo({ ...c, x: c.x + panStep }, 18);
        return;
      }
      if (e.key === "d" || e.key === "D" || e.key === "ArrowRight") {
        e.preventDefault();
        animateTo({ ...c, x: c.x - panStep }, 18);
        return;
      }

      if ((e.metaKey || e.ctrlKey) && !e.shiftKey && e.key.toLowerCase() === "z") {
        if (undoStrokeIdsRef.current.length > 0) {
          e.preventDefault();
          handleUndoDrawing();
          return;
        }
      }

      if (e.code === "Space") {
        e.preventDefault();
        setSpacePressed(true);
      } else if (e.key.toLowerCase() === "v") {
        setTool("select");
      } else if (e.key.toLowerCase() === "h") {
        setTool("pan");
      } else if (e.key.toLowerCase() === "b") {
        setTool("draw");
      } else if (e.key.toLowerCase() === "e") {
        setTool("erase");
      } else if (e.key === "0") {
        fitAllWindows();
      }
    };

    const onKeyUp = (e: KeyboardEvent) => {
      if (e.code === "Space") setSpacePressed(false);
    };

    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("keyup", onKeyUp);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("keyup", onKeyUp);
    };
  }, [
    selectedId,
    paletteOpen,
    filePickerOpen,
    followingPeerId,
    cameraRef,
    animateTo,
    bringToFront,
    handleDeleteWidget,
    handleUndoDrawing,
    handleSaveWidgetLocal,
    handleKillAllLocalShells,
    fitAllWindows,
    notify,
  ]);

  // Global clipboard paste for images (Ctrl+V / ⌘V)
  useEffect(() => {
    const onPaste = async (e: ClipboardEvent) => {
      if (document.querySelector("dialog[open]")) return;
      const items = e.clipboardData?.items;
      if (!items) return;
      for (const item of items) {
        if (item.type.startsWith("image/")) {
          const file = item.getAsFile();
          if (file) {
            const opened = await readDroppedOrPickedFile(file);
            const name = `clipboard-${new Date().toTimeString().slice(0, 5).replace(":", "")}.png`;
            await spawnWidgetFromFile({ ...opened, name, path: name });
          }
          break;
        }
      }
    };
    window.addEventListener("paste", onPaste);
    return () => window.removeEventListener("paste", onPaste);
  }, [spawnWidgetFromFile]);

  const isPanMode = tool === "pan" || spacePressed;
  const isDrawMode = !spacePressed && (tool === "draw" || tool === "erase");

  const applyLocalPixels = useCallback(
    (updates: RustCanvasPixel[]) => {
      if (updates.length === 0) return;
      const map = pixelsRef.current;
      const pending = pendingPixelsRef.current;
      for (const p of updates) {
        const key = pixelKey(p.x, p.y);
        if (p.color) {
          map.set(key, p);
        } else {
          map.delete(key);
        }
        pending.set(key, p);
      }
      setHasDrawing(map.size > 0 || strokesRef.current.size > 0);
      drawCanvasRef.current({ pixels: updates });
      if (pixelFlushTimerRef.current === null) {
        pixelFlushTimerRef.current = window.setTimeout(flushPendingPixels, 55);
      }
    },
    [flushPendingPixels]
  );

  const eraseAtWorldPoint = useCallback(
    (wx: number, wy: number) => {
      const eraserRadiusWorld = Math.max(8, brushWidth10 / 10);
      const hitStrokeIds = findHitStrokeIds(
        strokesRef.current,
        wx,
        wy,
        eraserRadiusWorld
      );
      if (hitStrokeIds.length > 0) {
        for (const id of hitStrokeIds) {
          strokesRef.current.delete(id);
          void drawingQueue.current?.submit(() => deleteCanvasStroke(id));
        }
        undoStrokeIdsRef.current = undoStrokeIdsRef.current.filter(
          (id) => !hitStrokeIds.includes(id)
        );
        setCanUndoDrawing(undoStrokeIdsRef.current.length > 0);
        setHasDrawing(
          pixelsRef.current.size > 0 || strokesRef.current.size > 0
        );
        drawCanvasRef.current({ strokeIds: hitStrokeIds });
      }
      const hitPixels = findHitPixels(
        pixelsRef.current,
        wx,
        wy,
        eraserRadiusWorld
      );
      if (hitPixels.length > 0) {
        applyLocalPixels(hitPixels);
      }
    },
    [brushWidth10, applyLocalPixels]
  );

  const handleClearDrawing = useCallback(async () => {
    const queue = drawingQueue.current;
    if (!queue) return notify(tRef.current.toastDrawingOffline);
    pixelsRef.current.clear();
    strokesRef.current.clear();
    activeStrokeRef.current = null;
    undoStrokeIdsRef.current = [];
    pendingPixelsRef.current.clear();
    if (pixelFlushTimerRef.current !== null) {
      window.clearTimeout(pixelFlushTimerRef.current);
      pixelFlushTimerRef.current = null;
    }
    setCanUndoDrawing(false);
    setHasDrawing(false);
    drawCanvasRef.current();
    if (await queue.submit(clearCanvasPixels)) notify(tRef.current.toastCanvasCleared);
  }, [notify]);

  const handleCanvasPointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    if (e.target !== e.currentTarget) return;
    if (e.button === 0 && isDrawMode) {
      if (!drawingQueue.current) return notify(tRef.current.toastDrawingOffline);
      if (followingPeerId) setFollowingPeerId(null);
      e.currentTarget.setPointerCapture(e.pointerId);
      const c = cameraRef.current;
      const wx = (e.clientX - c.x) / c.zoom;
      const wy = (e.clientY - c.y) / c.zoom;
      if (tool === "erase") {
        erasingRef.current = true;
        eraseAtWorldPoint(wx, wy);
      } else {
        const stroke: RustVectorStroke = {
          id: generateUuid(),
          color: hexToRgb(brushColor),
          width10: brushWidth10,
          points: [worldToStrokePoint(wx, wy)],
          updated_ts: Date.now(),
          updated_by: roomRef.current.nodeId || "self",
        };
        activeStrokeRef.current = stroke;
        setHasDrawing(true);
        drawCanvasRef.current("preview");
      }
      return;
    }
    if (e.button === 1 || e.button === 0) {
      if (followingPeerId) setFollowingPeerId(null);
      e.currentTarget.setPointerCapture(e.pointerId);
      const c = cameraRef.current;
      panDragRef.current = {
        startX: e.clientX,
        startY: e.clientY,
        origCamX: c.x,
        origCamY: c.y,
      };
    }
  };

  const handleCanvasPointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    const c = cameraRef.current;
    const wx = (e.clientX - c.x) / c.zoom;
    const wy = (e.clientY - c.y) / c.zoom;

    if (activeStrokeRef.current) {
      const nextPt = worldToStrokePoint(wx, wy);
      const pts = activeStrokeRef.current.points;
      const prevPt = pts[pts.length - 1];
      const minStep10 = Math.max(8, Math.round(14 / Math.max(0.25, c.zoom)));
      const dx = nextPt.x10 - prevPt.x10;
      const dy = nextPt.y10 - prevPt.y10;
      if (dx * dx + dy * dy >= minStep10 * minStep10) {
        pts.push(nextPt);
        drawCanvasRef.current("preview");
      }
      return;
    }

    if (erasingRef.current) {
      eraseAtWorldPoint(wx, wy);
      return;
    }

    if (panDragRef.current) {
      const dx = e.clientX - panDragRef.current.startX;
      const dy = e.clientY - panDragRef.current.startY;
      setImmediate({
        zoom: c.zoom,
        x: panDragRef.current.origCamX + dx,
        y: panDragRef.current.origCamY + dy,
      });
      return;
    }

    const active = widgetsRef.current.find((w) => w.id === selectedId);
    emitPresence(
      wx,
      wy,
      active?.id ?? null,
      active?.scrollRatio ?? 0,
      active?.topLine ?? 1
    );
  };

  const handleCanvasPointerUp = () => {
    if (activeStrokeRef.current) {
      const finished = activeStrokeRef.current;
      activeStrokeRef.current = null;
      strokesRef.current.set(finished.id, finished);
      undoStrokeIdsRef.current.push(finished.id);
      if (undoStrokeIdsRef.current.length > 100) {
        undoStrokeIdsRef.current.shift();
      }
      setCanUndoDrawing(true);
      setHasDrawing(true);
      drawCanvasRef.current({ strokeIds: [finished.id] });
      void drawingQueue.current?.submit(() => upsertCanvasStroke({
        id: finished.id,
        color: finished.color,
        width10: finished.width10,
        points: finished.points,
      }));
    }
    if (erasingRef.current) {
      erasingRef.current = false;
      flushPendingPixels();
    }
    panDragRef.current = null;
  };

  // Drag & Drop local files directly onto the infinite canvas
  const handleDrop = async (e: React.DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    setIsDraggingFile(false);
    const files = Array.from(e.dataTransfer.files);
    if (files.length === 0) return;

    const c = cameraRef.current;
    const dropWorld = {
      x: Math.round((e.clientX - c.x) / c.zoom),
      y: Math.round((e.clientY - c.y) / c.zoom),
    };
    for (let i = 0; i < files.length; i++) {
      const opened = await readDroppedOrPickedFile(files[i]);
      await spawnWidgetFromFile(opened, {
        x: dropWorld.x + i * 32,
        y: dropWorld.y + i * 32,
      });
    }
  };

  const followedPeer = useMemo(
    () => peers.find((p) => p.id === followingPeerId) ?? null,
    [peers, followingPeerId]
  );

  return (
    <main
      onDragOver={(e) => {
        e.preventDefault();
        setIsDraggingFile(true);
      }}
      onDragLeave={(e) => {
        if (e.currentTarget === e.target) setIsDraggingFile(false);
      }}
      onDrop={handleDrop}
      className="relative h-screen w-screen overflow-hidden bg-[var(--canvas-bg)]"
    >
      {/* Top Unified Glass Capsule HUDs */}
      {(editingName || (room.isRustConnected && !room.userName)) && (
        <NameDialog
          room={room}
          onCancel={() => setEditingName(false)}
          onSave={(name) => {
            setRoom((r) => ({ ...r, userName: name }));
            setEditingName(false);
          }}
        />
      )}
      {renderHeader ? renderHeader(fitAllWindows, id => {
        const w = widgetsRef.current.find(item => item.id === id);
        if (!w) return notify("这个窗口已关闭，可以重置体验房间。");
        setTool("select");
        bringToFront(id);
        const zoom = Math.max(MIN_ZOOM, Math.min(1.35, (viewport.w - 36) / w.width, (viewport.h - 194) / w.height));
        panToWorldPoint(w.x + w.width / 2, w.y + w.height / 2, zoom);
      }) : <TopHud
        room={room}
        onEditName={() => setEditingName(true)}
        peers={peers}
        followingPeerId={followingPeerId}
        chatOpen={chatOpen}
        unreadChatCount={unreadChatCount}
        contentFontSize={contentFontSize}
        onChangeFontSize={(next) => {
          setContentFontSize(next);
          notify(t.toastFontSize(next));
        }}
        onToggleChat={() => {
          setChatOpen((prev) => {
            const next = !prev;
            if (next) setUnreadChatCount(0);
            return next;
          });
        }}
        onToggleFollow={handleToggleFollow}
        onToggleAutoSave={() =>
          setRoom((r) => {
            const next = !r.autoSaveLocal;
            notify(next ? t.toastAutoSaveOn : t.toastAutoSaveOff);
            return { ...r, autoSaveLocal: next };
          })
        }
        onConnectPeerAddr={async (addr) => {
          const peerId = await connectPeerDirect(addr);
          notify(
            peerId
              ? t.toastPeerConnected(addr)
              : t.toastPeerConnectFailed(addr)
          );
        }}
        onKillAllLocalShells={() => void handleKillAllLocalShells()}
        onReconnectBackend={() => void connectToBackend()}
      />}

      {(room.saveError || pendingCount > 0) && (
        <button
          className="hud-capsule fixed top-16 left-4 z-40 max-w-[75vw] cursor-pointer truncate px-3 py-1 text-xs text-amber-700 dark:text-amber-300"
          onClick={() => void handleSaveAllModified()}
          title={t.retrySaveTitle}
        >
          {room.saveError ??
            `${room.isRustConnected ? t.syncing : t.offlinePending} · ${pendingCount}`}
        </button>
      )}
      {room.isRustConnected && offlineDrafts.length > 0 && (
        <div className="hud-capsule fixed bottom-20 left-1/2 z-40 flex max-w-[95vw] -translate-x-1/2 items-center gap-3 px-4 py-2 text-xs">
          <span className="text-slate-700 dark:text-slate-200">
            {t.offlineDraftsBanner(offlineDrafts.length)}
          </span>
          <button
            className="cursor-pointer font-medium text-teal-700 dark:text-teal-200"
            onClick={() => {
              const queue = queueRef.current;
              if (
                !queue ||
                !window.confirm(
                  t.offlineDraftsConfirm(
                    room.token,
                    offlineDrafts.map((w) => w.title).join("\n")
                  )
                )
              )
                return;
              const copies = offlineDrafts.map((w) => ({
                ...w,
                id: generateUuid(),
                zIndex: ++nextZRef.current,
              }));
              setWidgets((prev) => [...prev, ...copies]);
              for (const w of copies) queue.edit(w);
              setOfflineDrafts([]);
              offlineSaveFailed.current = !saveOffline([]);
            }}
          >
            {t.shareToRoom}
          </button>
          <button
            className="cursor-pointer text-slate-500 dark:text-slate-300"
            onClick={() => setOfflineDrafts([])}
          >
            {t.later}
          </button>
        </div>
      )}

      {/* @host Shared Shell Security Authorization Banner */}
      <SecurityToast
        request={shellGate}
        onAllow={async () => {
          if (!shellGate) return;
          const req = shellGate;
          setShellGate(null);
          const spawned = await decideHostShell({
            requester_id: req.requesterId,
            requester_name: req.requesterName,
            widget_id: req.id,
            allowed: true,
          });
          if (spawned) {
            const w = rustWidgetToCanvas(spawned);
            setWidgets((prev) =>
              prev.some((x) => x.id === w.id) ? prev : [...prev, w]
            );
            setSelectedId(w.id);
          }
          notify(t.toastAuthorizedShell(req.requesterName));
        }}
        onDeny={async () => {
          if (!shellGate) return;
          const req = shellGate;
          setShellGate(null);
          await decideHostShell({
            requester_id: req.requesterId,
            requester_name: req.requesterName,
            widget_id: req.id,
            allowed: false,
          });
          notify(t.toastDeniedShell(req.requesterName));
        }}
      />

      {/* Infinite Unbounded 2D Canvas */}
      <div
        ref={gridRef}
        data-canvas-viewport="true"
        onPointerDown={handleCanvasPointerDown}
        onPointerMove={handleCanvasPointerMove}
        onPointerUp={handleCanvasPointerUp}
        onPointerCancel={handleCanvasPointerUp}
        style={{
          backgroundImage: `radial-gradient(circle, var(--canvas-dot) 1px, transparent 1px)`,
          backgroundSize: `24px 24px`,
        }}
        className={`relative h-full w-full ${
          isPanMode
            ? "cursor-grab active:cursor-grabbing"
            : isDrawMode
              ? "cursor-crosshair"
              : "cursor-default"
        }`}
      >
        {/* Background HD Vector & TUI Pixel Drawing Layer */}
        <CanvasDrawingLayer
          pixelsRef={pixelsRef}
          strokesRef={strokesRef}
          activeStrokeRef={activeStrokeRef}
          cameraRef={cameraRef}
          drawRef={drawCanvasRef}
        />

        {/* Minimal sshx-style Empty Canvas Quick-Start */}
        {widgets.length === 0 && !isDrawMode && !hasDrawing && (
          <div className="pointer-events-none fixed inset-0 z-10 flex items-center justify-center px-6">
            <div
              onPointerDown={(e) => e.stopPropagation()}
              className="window-surface pointer-events-auto flex max-w-sm flex-col items-center rounded-2xl px-6 py-5 text-center"
            >
              <div className="mb-1 flex items-center gap-2 text-[14px] font-semibold text-slate-900 dark:text-slate-100">
                <span
                  className={`h-2 w-2 rounded-full ${
                    room.isRustConnected
                      ? "bg-emerald-500 shadow-[0_0_8px_#34d399] dark:bg-emerald-400"
                      : "bg-rose-500 dark:bg-rose-400"
                  }`}
                />
                <span className="font-mono-code">
                  {room.isRustConnected ? `#${room.token}` : t.emptyTitleOffline}
                </span>
              </div>
              <p className="mb-4 text-[12px] text-slate-500 dark:text-slate-400">
                {room.isRustConnected ? t.emptyHintConnected : t.emptyHintOffline}
              </p>
              <div className="flex flex-wrap justify-center gap-1.5">
                <button
                  type="button"
                  onClick={() => void createTerminal()}
                  className="inner-pill flex h-8 cursor-pointer items-center gap-1.5 border-teal-500/35 bg-teal-500/10 px-3 text-[12px] font-medium text-teal-700 hover:bg-teal-500/18 dark:border-teal-400/40 dark:bg-teal-500/12 dark:text-teal-200 dark:hover:bg-teal-500/20"
                >
                  <TerminalWindow size={14} />
                  <span>{t.newTerminal}</span>
                </button>
                <button
                  type="button"
                  onClick={handleOpenFileMount}
                  className="inner-pill flex h-8 cursor-pointer items-center gap-1.5 border-sky-500/35 bg-sky-500/10 px-3 text-[12px] font-medium text-sky-700 hover:bg-sky-500/18 dark:border-sky-400/40 dark:bg-sky-500/12 dark:text-sky-200 dark:hover:bg-sky-500/20"
                >
                  <FolderOpen size={14} />
                  <span>{t.openFile}</span>
                </button>
                <button
                  type="button"
                  onClick={() => void createMarkdown()}
                  className="inner-pill flex h-8 cursor-pointer items-center gap-1.5 border-violet-500/35 bg-violet-500/10 px-3 text-[12px] font-medium text-violet-700 hover:bg-violet-500/18 dark:border-violet-400/40 dark:bg-violet-500/12 dark:text-violet-200 dark:hover:bg-violet-500/20"
                >
                  <FileText size={14} />
                  <span>{t.newMarkdown}</span>
                </button>
              </div>
              <div className="font-mono-code mt-3.5 flex items-center gap-2 text-[10.5px] text-slate-400 dark:text-slate-500">
                <span>
                  {MOD_PREFIX}K {t.emptyShortcutCommands}
                </span>
                <span>·</span>
                <span>: {t.emptyShortcutTui}</span>
              </div>
            </div>
          </div>
        )}

        {/* World Transform Layer (GPU-composited via useSmoothCamera rAF) */}
        <div
          ref={worldRef}
          style={{
            transformOrigin: "0 0",
            willChange: "transform",
          }}
          className="absolute left-0 top-0"
        >
          {/* Whisper-subtle World Origin Crosshair (0,0) */}
          <div
            aria-hidden="true"
            className="pointer-events-none absolute -left-4 -top-4 h-8 w-8 opacity-20"
          >
            <div className="absolute left-4 top-0 h-8 w-px bg-slate-500" />
            <div className="absolute left-0 top-4 h-px w-8 bg-slate-500" />
          </div>

          {/* Floating Real CRDT Widgets */}
          {widgets.map((widget) => {
            const widgetPresences = scrollPresences.filter(
              (sp) => sp.widgetId === widget.id
            );
            const isFollowedWindow =
              followedPeer?.activeWidgetId === widget.id
                ? followedPeer.color
                : null;
            const extScroll = externalScrollTargets[widget.id];

            let headerActions: React.ReactNode = null;
            if (widget.type === "terminal") {
              const {session, atBottom} = widget.data;
              const active = room.isRustConnected && session.state === "running" && session.session_id;
              const status = !room.isRustConnected ? t.termReconnecting :
                ({
                  running: t.termRunning,
                  snapshot: t.termSnapshot,
                  offline: t.termOffline,
                  exited: t.termExited,
                })[session.state];
              headerActions = (
                <button
                  type="button"
                  title={`${status} · ${session.host}${active ? ` · ${t.termScrollBottom}` : ` · ${t.termReadOnly}`}`}
                  disabled={!active}
                  onClick={() => setExternalScrollTargets(prev => ({
                    ...prev, [widget.id]: {ratio: 1, seq: (prev[widget.id]?.seq ?? 0) + 1},
                  }))}
                  className={`inner-pill max-w-56 truncate px-2.5 text-[12.5px] font-medium ${active
                    ? "cursor-pointer border-emerald-500/35 bg-emerald-500/12 text-emerald-700 dark:border-emerald-400/35 dark:text-emerald-300"
                    : "border-amber-500/35 bg-amber-500/12 text-amber-700 dark:border-amber-400/35 dark:text-amber-300"}`}
                >
                  {status} · {session.host || widget.data.ownerName}
                  {active && !atBottom ? ` · L${widget.topLine} ↓` : ""}
                </button>
              );
            } else if (widget.type === "markdown") {
              const nextMode: "render" | "source" =
                widget.data.viewMode === "render" ? "source" : "render";
              headerActions = (
                <>
                  <button
                    type="button"
                    onClick={() =>
                      setWidgets((prev) =>
                        prev.map((w) =>
                          w.id === widget.id && w.type === "markdown"
                            ? {
                                ...w,
                                data: { ...w.data, viewMode: nextMode },
                              }
                            : w
                        )
                      )
                    }
                    title={
                      widget.data.viewMode === "render"
                        ? t.mdSwitchToSource
                        : t.mdSwitchToRender
                    }
                    className="inner-pill cursor-pointer px-2.5 text-[12.5px] font-medium text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-slate-100"
                  >
                    {widget.data.viewMode === "render" ? t.mdRender : t.mdSource}
                  </button>
                  <LocalSavePill
                    saveState={widget.data.file.saveState}
                    onSave={() =>
                      void handleSaveWidgetLocal(
                        widget.id,
                        widget.data.file.saveState === "scratch"
                      )
                    }
                  />
                </>
              );
            } else if (widget.type === "code") {
              headerActions = (
                <>
                  <span className="inner-pill font-mono-code flex items-center px-2.5 text-[12px] text-slate-600 dark:text-slate-300">
                    {widget.data.language}
                  </span>
                  <LocalSavePill
                    saveState={widget.data.file.saveState}
                    onSave={() =>
                      void handleSaveWidgetLocal(
                        widget.id,
                        widget.data.file.saveState === "scratch"
                      )
                    }
                  />
                </>
              );
            } else if (widget.type === "image") {
              headerActions = (
                <button
                  type="button"
                  onClick={() => {
                    downloadDataUrl(widget.data.src, widget.data.filename);
                    notify(t.toastSavedImage(widget.data.filename));
                  }}
                  className="inner-pill flex cursor-pointer items-center gap-1.5 px-2.5 text-[12.5px] font-medium text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-slate-100"
                >
                  <DownloadSimple size={14} />
                  <span>{t.imageSave}</span>
                </button>
              );
            }

            const suggestedCommentAnchor =
              widget.type === "code" && widget.data.pinnedRange
                ? `L${widget.data.pinnedRange[0]}–L${widget.data.pinnedRange[1]}`
                : widget.type === "terminal"
                  ? `L${widget.topLine}`
                  : widget.type === "image" && widget.data.pins.length > 0
                    ? `Pin(${Math.round(widget.data.pins[widget.data.pins.length - 1].nx * 100)}%,${Math.round(widget.data.pins[widget.data.pins.length - 1].ny * 100)}%)`
                    : widget.type === "markdown"
                      ? `L${widget.topLine}`
                      : null;

            return (
              <CanvasWindow
                key={widget.id}
                widget={widget}
                isSelected={widget.id === selectedId}
                followedAccent={isFollowedWindow}
                zoom={camera.zoom}
                scrollPresences={widgetPresences}
                suggestedCommentAnchor={suggestedCommentAnchor}
                headerActions={headerActions}
                onSelect={() => bringToFront(widget.id)}
                onAddComment={async (body, anchor) => {
                  const scope = scopeRef.current;
                  const created = await addRustComment({
                    guest: guestAuthor(roomRef.current),
                    widget_id: widget.id,
                    author_color: selfColor,
                    anchor,
                    body,
                  });
                  if (scope !== scopeRef.current) return false;
                  if (!created) {
                    notify(t.toastCommentFailed);
                    return false;
                  }
                  const uiComment = rustCommentToUi(created);
                  setWidgets((prev) =>
                    prev.map((w) =>
                      w.id === widget.id &&
                      !w.comments.some((c) => c.id === uiComment.id)
                        ? { ...w, comments: [...w.comments, uiComment] }
                        : w
                    )
                  );
                  notify(t.toastCommentAdded);
                  return true;
                }}
                onToggleResolveComment={async (commentId, resolved) => {
                  // Only ordered comment_resolved events change the status.
                  // A delayed HTTP response may follow another user's reopen.
                  const scope = scopeRef.current;
                  const ok = await resolveRustComment({
                    widget_id: widget.id,
                    comment_id: commentId,
                    resolved,
                  });
                  if (!ok && scope === scopeRef.current) notify(t.toastCommentStatusFailed);
                }}
                onMove={(x, y) =>
                  setWidgets((prev) =>
                    prev.map((w) => {
                      if (w.id !== widget.id) return w;
                      const updated = { ...w, x, y };
                      syncMoveResize(updated);
                      return updated;
                    })
                  )
                }
                onResize={(width, height) => {
                  setWidgets((prev) =>
                    prev.map((w) => {
                      if (w.id !== widget.id) return w;
                      const updated = { ...w, width, height };
                      syncMoveResize(updated);
                      return updated;
                    })
                  );
                }}
                onToggleSyncScroll={() => {
                  const target = widgetsRef.current.find(
                    (w) => w.id === widget.id
                  );
                  const next = !(target?.syncScroll ?? false);
                  setWidgets((prev) =>
                    prev.map((w) =>
                      w.id === widget.id ? { ...w, syncScroll: next } : w
                    )
                  );
                  void setWidgetSyncMode(widget.id, next, guestAuthor(roomRef.current));
                  notify(
                    next
                      ? t.toastSyncScrollOn(widget.title)
                      : t.toastSyncScrollOff(widget.title)
                  );
                }}
                onClose={() => handleDeleteWidget(widget.id)}
                onJumpToPresence={(p) => {
                  setExternalScrollTargets((prev) => ({
                    ...prev,
                    [widget.id]: {
                      ratio: p.scrollRatio,
                      seq: (prev[widget.id]?.seq ?? 0) + 1,
                    },
                  }));
                  notify(t.toastScrolledTo(p.label));
                }}
              >
                {widget.type === "terminal" && (!room.isRustConnected ||
                  widget.data.session.state !== "running" || !widget.data.session.session_id) && (
                  <div className="flex h-full min-h-0 flex-col bg-[#fafbfc] dark:bg-[#0b0e14]">
                    {(!room.isRustConnected || widget.data.session.state === "offline" || widget.data.session.state === "exited") && (
                      <div role="status" className="shrink-0 border-b border-amber-500/25 bg-amber-500/10 px-3 py-2 text-xs leading-relaxed text-amber-900 dark:text-amber-200">
                        {!room.isRustConnected ? t.termConnectionLost
                          : widget.data.session.state === "offline"
                            ? t.termHostOffline(widget.data.session.host || widget.data.ownerName)
                            : t.termProcessExited}
                      </div>
                    )}
                    <pre className="tcanvas-scroll min-h-0 flex-1 overflow-auto p-3 font-mono-code text-slate-700 select-text dark:text-slate-300"
                      style={{fontSize: contentFontSize}} data-allow-native-scroll="true">
                      {widget.data.lines.map(line => line.text).join("\n").trimEnd() || t.termNoOutput}
                    </pre>
                    <div className="flex flex-wrap items-center justify-between gap-1 border-t border-slate-900/10 px-3 py-2 text-xs dark:border-white/10">
                      <span className="text-slate-500 dark:text-slate-400">
                        {t.termReadOnly} · {widget.data.session.host || widget.data.ownerName}
                      </span>
                      {room.isRustConnected &&
                        <button className="inner-pill cursor-pointer px-2 text-teal-700 dark:text-teal-200"
                          title={room.workspaceDir} onClick={() => void createTerminal()}>
                          {room.isGuest ? t.termNewOnHost : t.termNewLocal}
                        </button>}
                    </div>
                  </div>
                )}
                {widget.type === "terminal" && room.isRustConnected &&
                  widget.data.session.state === "running" && widget.data.session.session_id && (
                  <TerminalWidget
                    key={sessionEpoch + "/" + widget.data.session.session_id}
                    widgetId={widget.id}
                    data={widget.data}
                    hostOs={room.osKind}
                    fontSize={contentFontSize}
                    externalScroll={extScroll}
                    onSendRawInput={(raw) => {
                      const id = widget.data.session.session_id;
                      if (id) void sendRustPtyInput(widget.id, raw, id).then(ok => {
                        if (!ok) notify(t.toastTermInputFailed);
                      });
                    }}
                    onResizePty={(rows, cols) => {
                      void resizeRustPty(widget.id, rows, cols);
                    }}
                    onScrollChange={(ratio, topLine, isAtBottom) => {
                      lastLocalScrollAtRef.current[widget.id] = performance.now();
                      setWidgets((prev) =>
                        prev.map((w) =>
                          w.id === widget.id && w.type === "terminal"
                            ? {
                                ...w,
                                scrollRatio: ratio,
                                topLine,
                                data: { ...w.data, atBottom: isAtBottom },
                              }
                            : w
                        )
                      );
                      emitPresence(
                        lastCursorWorldRef.current.x,
                        lastCursorWorldRef.current.y,
                        widget.id,
                        ratio,
                        topLine
                      );
                    }}
                  />
                )}

                {widget.type === "markdown" && (
                  <MarkdownWidget
                    data={widget.data}
                    externalScroll={extScroll}
                    onChangeContent={(content) => editDocument(widget.id, content)}
                    onFormatTables={async () => {
                      const formatted = await formatMarkdownViaRust(
                        widget.data.content
                      );
                      const latest = widgetsRef.current.find(w => w.id === widget.id);
                      if (!formatted || latest?.type !== "markdown" || latest.data.content !== widget.data.content) return;
                      editDocument(widget.id, formatted);
                      notify(t.toastAlignedTables);
                    }}
                    onSaveLocal={(forceSaveAs) =>
                      void handleSaveWidgetLocal(widget.id, forceSaveAs)
                    }
                    onScrollChange={(ratio, topLine) => {
                      lastLocalScrollAtRef.current[widget.id] = performance.now();
                      setWidgets((prev) =>
                        prev.map((w) =>
                          w.id === widget.id
                            ? { ...w, scrollRatio: ratio, topLine }
                            : w
                        )
                      );
                      emitPresence(
                        lastCursorWorldRef.current.x,
                        lastCursorWorldRef.current.y,
                        widget.id,
                        ratio,
                        topLine
                      );
                    }}
                  />
                )}

                {widget.type === "code" && (
                  <CodeWidget
                    data={widget.data}
                    externalScroll={extScroll}
                    onChangeContent={(content) => editDocument(widget.id, content)}
                    onPinRange={(range) => {
                      setWidgets((prev) =>
                        prev.map((w) => {
                          if (w.id !== widget.id || w.type !== "code") return w;
                          const updated: CanvasWidget = {
                            ...w,
                            data: { ...w.data, pinnedRange: range },
                          };
                          syncWidgetUpsert(updated);
                          return updated;
                        })
                      );
                      if (range) {
                        notify(t.toastPinnedLines(range[0], range[1]));
                      }
                    }}
                    onScrollChange={(ratio, topLine) => {
                      lastLocalScrollAtRef.current[widget.id] = performance.now();
                      setWidgets((prev) =>
                        prev.map((w) =>
                          w.id === widget.id
                            ? { ...w, scrollRatio: ratio, topLine }
                            : w
                        )
                      );
                      emitPresence(
                        lastCursorWorldRef.current.x,
                        lastCursorWorldRef.current.y,
                        widget.id,
                        ratio,
                        topLine
                      );
                    }}
                  />
                )}

                {widget.type === "image" && (
                  <ImageWidget
                    data={widget.data}
                    onAddOrMovePin={(nx, ny) => {
                      setWidgets((prev) =>
                        prev.map((w) => {
                          if (w.id !== widget.id || w.type !== "image")
                            return w;
                          const selfId = roomRef.current.nodeId || "self";
                          const withoutSelf = w.data.pins.filter(
                            (p) => p.peerId !== selfId
                          );
                          const pin = {
                            id: `pin-${selfId}`, peerId: selfId, peerName: roomRef.current.userName,
                            color: selfColor, nx, ny,
                          };
                          queueRef.current?.pin(w.id, {
                            id: pin.id, peer_id: selfId, peer_name: pin.peerName, color: selfColor,
                            nx: Math.round(nx * 10000), ny: Math.round(ny * 10000),
                          });
                          return {
                            ...w,
                            data: {
                              ...w.data,
                              pins: [...withoutSelf, pin],
                            },
                          };
                        })
                      );
                    }}
                  />
                )}
              </CanvasWindow>
            );
          })}

          {/* Real Remote Collaborator Cursors (always rendered ABOVE every widget!) */}
          {cursorPeers.map((peer) => (
            <div
              key={peer.id}
              style={{
                transform: `translate3d(${peer.worldX}px, ${peer.worldY}px, 0)`,
              }}
              className="pointer-events-none absolute left-0 top-0 z-[9999] transition-transform duration-75 ease-out"
            >
              <svg
                width="17"
                height="17"
                viewBox="0 0 18 18"
                fill="none"
                className="drop-shadow-[0_2px_6px_rgba(0,0,0,0.7)]"
              >
                <path
                  d="M2.2 1.8L15.4 7.1L9.6 9.3L7.4 15.1L2.2 1.8Z"
                  fill={peer.color}
                  stroke={theme === "dark" ? "#090b10" : "#ffffff"}
                  strokeWidth="1.2"
                  strokeLinejoin="round"
                />
              </svg>
              <span
                style={{ backgroundColor: peer.color }}
                className="ml-3 -mt-0.5 inline-block rounded-full px-2 py-0.5 text-[10.5px] font-semibold text-slate-950 shadow-lg"
              >
                {peer.name}
              </span>
            </div>
          ))}
        </div>
      </div>

      {/* Off-Screen Real Peer Edge Indicators */}
      <EdgePeerIndicators
        peers={cursorPeers}
        camera={camera}
        viewportWidth={viewport.w}
        viewportHeight={viewport.h}
        onJumpToPeer={(peer) => {
          panToWorldPoint(peer.worldX, peer.worldY);
          notify(t.toastJumpedToPeer(peer.name));
        }}
      />

      {/* Bottom-Center Unified Glass Capsule Dock */}
      <BottomDock
        tool={tool}
        zoom={camera.zoom}
        brushColor={brushColor}
        brushWidth10={brushWidth10}
        hasDrawing={hasDrawing}
        canUndoDrawing={canUndoDrawing}
        onSetTool={setTool}
        onSetBrushColor={setBrushColor}
        onSetBrushWidth10={setBrushWidth10}
        onUndoDrawing={handleUndoDrawing}
        onClearDrawing={() => void handleClearDrawing()}
        onCreateTerminal={() => void createTerminal()}
        onCreateMarkdown={() => void createMarkdown()}
        onCreateCode={() => void createCode()}
        onCreateImage={() => void handlePickOsFile()}
        onOpenLocalFile={handleOpenFileMount}
        onZoomIn={() => zoomAtPoint(1.18, viewport.w / 2, viewport.h / 2, 16)}
        onZoomOut={() =>
          zoomAtPoint(1 / 1.18, viewport.w / 2, viewport.h / 2, 16)
        }
        onResetOrFitZoom={handleResetOrFitZoom}
        onOpenCommandPalette={() => {
          setPaletteInitialQuery("");
          setPaletteOpen(true);
        }}
      />

      {/* Real Workspace File Picker */}
      <WorkspaceFilePicker
        open={filePickerOpen}
        workspaceDir={room.workspaceDir}
        onClose={() => setFilePickerOpen(false)}
        onSelectWorkspaceFile={(relPath) => void handleMountWorkspacePath(relPath)}
        onPickOsFile={() => void handlePickOsFile()}
      />

      {/* LAN P2P Room Chat Panel */}
      <RoomChatPanel
        open={chatOpen}
        roomToken={room.token}
        messages={chatMessages}
        selfNodeId={room.nodeId}
        onSend={async (body) => {
          const sent = await sendRustChat({ guest: guestAuthor(room), sender_color: selfColor, body });
          if (sent) {
            const uiMsg: RoomChatMessage = {
              id: sent.id,
              senderId: sent.sender_id,
              senderName: sent.sender_name,
              senderColor: sent.sender_color,
              body: sent.body,
              sentAtMs: sent.sent_at_ms,
            };
            setChatMessages((prev) =>
              prev.some((m) => m.id === uiMsg.id) ? prev : [...prev, uiMsg]
            );
          }
        }}
        onClose={() => setChatOpen(false)}
      />

      {/* Command Palette (⌘K / Ctrl+K / TUI `:` mode) */}
      <CommandPalette
        open={paletteOpen}
        initialQuery={paletteInitialQuery}
        peers={cursorPeers}
        onClose={() => setPaletteOpen(false)}
        onExecuteTuiCommand={handleExecuteTuiCommand}
        onCreateTerminal={() => void createTerminal()}
        onCreateMarkdown={() => void createMarkdown()}
        onCreateCode={() => void createCode()}
        onCreateImage={() => void handlePickOsFile()}
        onOpenFilePicker={handleOpenFileMount}
        onSaveAll={() => void handleSaveAllModified()}
        onFitAll={fitAllWindows}
        onFollowPeer={(peerId) => handleToggleFollow(peerId)}
        onRequestHostShell={() => void handleRequestHostShell()}
        onKillAllLocalShells={() => void handleKillAllLocalShells()}
      />

      {/* Subtle Capsule Feedback Toast */}
      {toast && (
        <div className="pointer-events-none fixed bottom-16 left-1/2 z-50 -translate-x-1/2">
          <div className="hud-capsule flex h-8 items-center px-3.5 text-[12px] font-medium text-slate-800 dark:text-slate-200">
            {toast}
          </div>
        </div>
      )}

      {/* Drag-and-Drop Local File Overlay */}
      {isDraggingFile && (
        <div className="pointer-events-none fixed inset-4 z-50 flex items-center justify-center rounded-3xl border-2 border-dashed border-teal-500/60 bg-teal-500/[0.06] backdrop-blur-xs dark:border-teal-400/60">
          <div className="hud-capsule flex h-11 items-center gap-2 border-teal-500/50 px-5 text-[13px] font-medium text-teal-700 dark:border-teal-400/50 dark:text-teal-200">
            {t.dropOverlay}
          </div>
        </div>
      )}
    </main>
  );
}

export default App;
