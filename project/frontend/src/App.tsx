import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  DownloadSimple,
  FileText,
  FolderOpen,
  TerminalWindow,
} from "@phosphor-icons/react";
import { BottomDock, type CanvasTool } from "./components/BottomDock";
import { CanvasWindow } from "./components/CanvasWindow";
import { CommandPalette } from "./components/CommandPalette";
import { EdgePeerIndicators } from "./components/EdgePeerIndicators";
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
  connectPeerDirect,
  decideHostShell,
  decodeBase64ToBytes,
  deleteRustWidget,
  detectLanguageFromFilename,
  downloadDataUrl,
  fetchFullState,
  forceSaveRoom,
  formatMarkdownViaRust,
  isTauriRuntime,
  killRustPty,
  moveResizeRustWidget,
  pickOsFile,
  readDroppedOrPickedFile,
  readWorkspaceFile,
  requestHostShell,
  resizeRustPty,
  resolveRustComment,
  saveLocalFile,
  sendRustChat,
  sendRustPtyInput,
  setWidgetSyncMode,
  spawnRustPty,
  subscribeRustEvents,
  upsertRustWidget,
  type OpenedLocalFile,
} from "./lib/bridge";
import { emitPtyRawBytes } from "./lib/ptyBus";
import { generateUuid } from "./lib/platform";
import {
  canvasWidgetToRustKind,
  deterministicPeerColor,
  linesToTerminalLines,
  peerAvatarGradient,
  rustCommentToUi,
  rustWidgetToCanvas,
} from "./lib/widgetCodec";
import type {
  CanvasWidget,
  PeerInfo,
  RoomChatMessage,
  RoomInfo,
  ShellPermissionRequest,
  WidgetScrollPresence,
} from "./types/workspace";

export function App() {
  const [widgets, setWidgets] = useState<CanvasWidget[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [peers, setPeers] = useState<PeerInfo[]>([]);
  const [scrollPresences, setScrollPresences] = useState<WidgetScrollPresence[]>(
    []
  );
  const [followingPeerId, setFollowingPeerId] = useState<string | null>(null);
  const [tool, setTool] = useState<CanvasTool>("select");
  const [spacePressed, setSpacePressed] = useState(false);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [paletteInitialQuery, setPaletteInitialQuery] = useState("");
  const [filePickerOpen, setFilePickerOpen] = useState(false);
  const [chatOpen, setChatOpen] = useState(false);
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
    userName: "Local",
    token: "rust-p2p",
    lanIp: "127.0.0.1",
    tcpPort: 0,
    workspaceDir: "",
    peerCount: 1,
    isTauriRuntime: isTauriRuntime(),
    isRustConnected: false,
    autoSaveLocal: false,
  }));

  const [viewport, setViewport] = useState(() => ({
    w: typeof window !== "undefined" ? window.innerWidth : 1440,
    h: typeof window !== "undefined" ? window.innerHeight : 900,
  }));

  const worldRef = useRef<HTMLDivElement | null>(null);
  const gridRef = useRef<HTMLDivElement | null>(null);
  const widgetsRef = useRef<CanvasWidget[]>([]);
  widgetsRef.current = widgets;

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
    });

  const panDragRef = useRef<{
    startX: number;
    startY: number;
    origCamX: number;
    origCamY: number;
  } | null>(null);

  const toastTimerRef = useRef<number | null>(null);
  const nextZRef = useRef<number>(10);
  const moveThrottleRef = useRef<Record<string, number>>({});
  const upsertDebounceRef = useRef<Record<string, number>>({});
  const ptyResizeDebounceRef = useRef<Record<string, number>>({});
  const presenceThrottleRef = useRef<number>(0);
  const followingPeerIdRef = useRef<string | null>(null);
  followingPeerIdRef.current = followingPeerId;
  // Anti-wobble guards: local scroll baton (450ms) + remote scroll change tracking + follow camera deadzone
  const lastLocalScrollAtRef = useRef<Record<string, number>>({});
  const lastRemoteScrollRef = useRef<
    Record<string, { widgetId: string; permille: number }>
  >({});
  const lastFollowedCamRef = useRef<{ cx: number; cy: number; zoom: number } | null>(null);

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
  const chatOpenRef = useRef<boolean>(false);
  chatOpenRef.current = chatOpen;

  const connectToBackend = useCallback(async () => {
    const seq = ++connectSeqRef.current;
    sseCleanupRef.current?.();
    sseCleanupRef.current = null;

    const full = await fetchFullState();
    // Guard against React StrictMode unmount or a newer connectToBackend call racing us!
    if (seq !== connectSeqRef.current) return;

    if (!full) {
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
    setRoom((r) => ({
      ...r,
      nodeId: status.node_id,
      userName: status.user_name,
      token: status.room_token,
      lanIp: status.lan_ip || "127.0.0.1",
      tcpPort: status.tcp_port,
      workspaceDir: status.workspace_dir,
      peerCount: status.peers.length + 1,
      isRustConnected: true,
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
    const hydratedWidgets = rustWidgets.map((rw) => {
      const cw = rustWidgetToCanvas(rw);
      return syncedSet.has(cw.id) ? { ...cw, syncScroll: true } : cw;
    });
    nextZRef.current = Math.max(
      10,
      ...hydratedWidgets.map((w) => w.zIndex + 1)
    );
    setWidgets(hydratedWidgets);
    if (hydratedWidgets.length > 0) {
      setSelectedId(hydratedWidgets[hydratedWidgets.length - 1].id);
    }

    // Hydrate real connected LAN peers
    const presenceById = new Map(presences.map((p) => [p.node_id, p]));
    const initialPeers: PeerInfo[] = status.peers.map((p) => {
      const pres = presenceById.get(p.node_id);
      const color = pres?.color ?? deterministicPeerColor(p.node_id);
      return {
        id: p.node_id,
        name: p.user_name,
        initials: (p.user_name[0] ?? "?").toUpperCase(),
        color,
        avatarBg: peerAvatarGradient(color),
        worldX: pres?.world_x ?? 200,
        worldY: pres?.world_y ?? 200,
        viewCx: pres?.view_cx,
        viewCy: pres?.view_cy,
        viewZoom:
          pres?.view_zoom_permille && pres.view_zoom_permille > 0
            ? pres.view_zoom_permille / 1000
            : undefined,
        activeWidgetId: pres?.active_widget_id ?? undefined,
        activity: pres?.label || "Online on LAN",
      };
    });
    setPeers(initialPeers);

    setScrollPresences(
      presences
        .filter((p) => Boolean(p.active_widget_id))
        .map((p) => ({
          peerId: p.node_id,
          peerName: p.user_name,
          color: p.color,
          widgetId: p.active_widget_id!,
          scrollRatio: p.scroll_permille / 10000,
          label: p.label || `${p.user_name} · L${p.top_line}`,
        }))
    );

    sseCleanupRef.current = subscribeRustEvents(
      (ev) => {
        if (ev.type === "state_snapshot") {
          setWidgets((prev) => {
            const byId = new Map(prev.map((w) => [w.id, w]));
            const next = ev.widgets.map((rw) =>
              rustWidgetToCanvas(rw, byId.get(rw.id))
            );
            nextZRef.current = Math.max(
              nextZRef.current,
              ...next.map((w) => w.zIndex + 1)
            );
            return next;
          });
        } else if (ev.type === "widget_upsert") {
          setWidgets((prev) => {
            const idx = prev.findIndex((w) => w.id === ev.widget.id);
            const converted = rustWidgetToCanvas(
              ev.widget,
              idx >= 0 ? prev[idx] : undefined
            );
            if (idx >= 0) {
              const copy = [...prev];
              copy[idx] = converted;
              return copy;
            }
            return [...prev, converted];
          });
        } else if (ev.type === "widget_move_resize") {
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
          setWidgets((prev) => prev.filter((w) => w.id !== ev.id));
        } else if (ev.type === "pty_raw") {
          emitPtyRawBytes(ev.widget_id, decodeBase64ToBytes(ev.data_b64));
        } else if (ev.type === "comment_added") {
          const uiComment = rustCommentToUi(ev.comment);
          setWidgets((prev) =>
            prev.map((w) => {
              if (w.id !== ev.widget_id) return w;
              if (w.comments.some((c) => c.id === uiComment.id)) return w;
              return { ...w, comments: [...w.comments, uiComment] };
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
        } else if (ev.type === "pty_output") {
          setWidgets((prev) =>
            prev.map((w) =>
              w.id === ev.widget_id && w.type === "terminal"
                ? {
                    ...w,
                    data: {
                      ...w.data,
                      lines: linesToTerminalLines(ev.widget_id, ev.lines),
                    },
                  }
                : w
            )
          );
        } else if (ev.type === "peer_connected") {
          const color = deterministicPeerColor(ev.node_id);
          setPeers((prev) => {
            if (prev.some((p) => p.id === ev.node_id)) return prev;
            return [
              ...prev,
              {
                id: ev.node_id,
                name: ev.user_name,
                initials: (ev.user_name[0] ?? "?").toUpperCase(),
                color,
                avatarBg: peerAvatarGradient(color),
                worldX: 300,
                worldY: 220,
                activity: "Joined room",
              },
            ];
          });
          setRoom((r) => ({ ...r, peerCount: r.peerCount + 1 }));
          notify(`LAN peer joined: ${ev.user_name}`);
        } else if (ev.type === "peer_disconnected") {
          setPeers((prev) => prev.filter((p) => p.id !== ev.node_id));
          setScrollPresences((prev) =>
            prev.filter((sp) => sp.peerId !== ev.node_id)
          );
          setRoom((r) => ({ ...r, peerCount: Math.max(1, r.peerCount - 1) }));
        } else if (ev.type === "widget_sync_mode") {
          setWidgets((prev) =>
            prev.map((w) =>
              w.id === ev.widget_id ? { ...w, syncScroll: ev.enabled } : w
            )
          );
          const target = widgetsRef.current.find((w) => w.id === ev.widget_id);
          if (ev.by_name !== roomRef.current.userName) {
            notify(
              ev.enabled
                ? `${ev.by_name} enabled Sync Scroll on ${target?.title ?? "window"}`
                : `${ev.by_name} disabled Sync Scroll on ${target?.title ?? "window"}`
            );
          }
        } else if (ev.type === "viewport_presence") {
          const p = ev.presence;
          const peerZoom =
            p.view_zoom_permille && p.view_zoom_permille > 0
              ? p.view_zoom_permille / 1000
              : undefined;
          setPeers((prev) => {
            const exists = prev.some((x) => x.id === p.node_id);
            const updated: PeerInfo = {
              id: p.node_id,
              name: p.user_name,
              initials: (p.user_name[0] ?? "?").toUpperCase(),
              color: p.color,
              avatarBg: peerAvatarGradient(p.color),
              worldX: p.world_x,
              worldY: p.world_y,
              viewCx: p.view_cx,
              viewCy: p.view_cy,
              viewZoom: peerZoom,
              activeWidgetId: p.active_widget_id ?? undefined,
              activity: p.label || "Active",
            };
            if (!exists) return [...prev, updated];
            return prev.map((x) => (x.id === p.node_id ? updated : x));
          });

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

          if (p.active_widget_id) {
            const ratio = p.scroll_permille / 10000;
            const targetWidgetId = p.active_widget_id;
            setScrollPresences((prev) => {
              const nextItem: WidgetScrollPresence = {
                peerId: p.node_id,
                peerName: p.user_name,
                color: p.color,
                widgetId: targetWidgetId,
                scrollRatio: ratio,
                label: p.label || `${p.user_name} · L${p.top_line}`,
              };
              const without = prev.filter((sp) => sp.peerId !== p.node_id);
              return [...without, nextItem];
            });

            // Only apply remote scroll if:
            // 1) Remote peer's scroll actually changed (ignore mouse-only presence packets!)
            // 2) Local user hasn't actively scrolled this widget in the last 450ms (no tug-of-war!)
            const prevRem = lastRemoteScrollRef.current[p.node_id];
            const remoteScrollChanged =
              !prevRem ||
              prevRem.widgetId !== targetWidgetId ||
              Math.abs(prevRem.permille - p.scroll_permille) >= 15;
            lastRemoteScrollRef.current[p.node_id] = {
              widgetId: targetWidgetId,
              permille: p.scroll_permille,
            };

            const localRecentlyScrolled =
              performance.now() - (lastLocalScrollAtRef.current[targetWidgetId] ?? 0) < 450;

            const targetW = widgetsRef.current.find(
              (w) => w.id === targetWidgetId
            );
            if (
              targetW &&
              (targetW.syncScroll || isFollowingThisPeer) &&
              remoteScrollChanged &&
              !localRecentlyScrolled
            ) {
              setExternalScrollTargets((prev) => ({
                ...prev,
                [targetWidgetId]: {
                  ratio,
                  seq: (prev[targetWidgetId]?.seq ?? 0) + 1,
                },
              }));
            }
          }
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
              ? `${ev.host_name} approved your shared shell`
              : `${ev.host_name} denied your shared shell request`
          );
        }
      },
      () => {
        setRoom((r) => ({ ...r, isRustConnected: false }));
      }
    );
  }, [animateTo, cameraRef, notify]);

  useEffect(() => {
    void connectToBackend();
    return () => {
      connectSeqRef.current += 1;
      sseCleanupRef.current?.();
      sseCleanupRef.current = null;
    };
  }, [connectToBackend]);

  // Auto-retry connecting every 2.5s if backend starts slightly after frontend
  useEffect(() => {
    if (room.isRustConnected) return;
    const timer = window.setInterval(() => {
      void connectToBackend();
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
      force = false
    ) => {
      if (!roomRef.current.isRustConnected) return;
      const now = performance.now();
      if (!force && now - presenceThrottleRef.current < 45) return;
      presenceThrottleRef.current = now;

      lastCursorWorldRef.current = { x: worldX, y: worldY };
      const c = cameraRef.current;
      const viewCx = Math.round((window.innerWidth / 2 - c.x) / c.zoom);
      const viewCy = Math.round((window.innerHeight / 2 - c.y) / c.zoom);
      const viewZoomPermille = Math.max(200, Math.min(3000, Math.round(c.zoom * 1000)));
      const label = `${roomRef.current.userName} · L${Math.max(1, topLine)}`;

      void broadcastRustPresence({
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
      });
    },
    [cameraRef, selfColor]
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
  }, [camera.x, camera.y, camera.zoom, room.isRustConnected, followingPeerId, selectedId, emitPresence]);

  // Throttled CRDT Move/Resize broadcast (80ms)
  const syncMoveResize = useCallback((w: CanvasWidget) => {
    const prevTimer = moveThrottleRef.current[w.id];
    if (prevTimer) window.clearTimeout(prevTimer);
    moveThrottleRef.current[w.id] = window.setTimeout(() => {
      void moveResizeRustWidget({
        id: w.id,
        x: Math.round(w.x),
        y: Math.round(w.y),
        width: Math.round(w.width),
        height: Math.round(w.height),
        z_index: w.zIndex,
      });
    }, 80);
  }, []);

  // Debounced CRDT Upsert broadcast for Markdown / Code / Image edits (150ms)
  const syncWidgetUpsert = useCallback((w: CanvasWidget) => {
    const prevTimer = upsertDebounceRef.current[w.id];
    if (prevTimer) window.clearTimeout(prevTimer);
    upsertDebounceRef.current[w.id] = window.setTimeout(() => {
      void upsertRustWidget({
        id: w.id,
        x: Math.round(w.x),
        y: Math.round(w.y),
        width: Math.round(w.width),
        height: Math.round(w.height),
        z_index: w.zIndex,
        kind: canvasWidgetToRustKind(w),
      });
    }, 150);
  }, []);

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
        } else {
          panToWorldPoint(peer.worldX, peer.worldY);
        }
      }
      notify(`Following ${peer.name} · Scroll or press Esc to detach`);
    },
    [peers, panToWorldPoint, bringToFront, notify]
  );

  const handleSaveWidgetLocal = useCallback(
    async (widgetId: string | null, forceSaveAs = false) => {
      if (!widgetId) return;
      const target = widgetsRef.current.find((w) => w.id === widgetId);
      if (!target || (target.type !== "markdown" && target.type !== "code")) {
        return;
      }
      const result = await saveLocalFile(
        target.data.file,
        target.data.content,
        forceSaveAs
      );
      if (!result.ok) return;

      setWidgets((prev) =>
        prev.map((w) => {
          if (w.id !== widgetId) return w;
          if (w.type === "markdown") {
            const updated: CanvasWidget = {
              ...w,
              title: result.path,
              data: {
                ...w.data,
                file: {
                  ...w.data.file,
                  path: result.path,
                  fileHandle: result.fileHandle ?? w.data.file.fileHandle,
                  saveState: "synced",
                  savedSnapshot: w.data.content,
                  lastSavedAt: "just now",
                },
              },
            };
            syncWidgetUpsert(updated);
            return updated;
          }
          if (w.type === "code") {
            const updated: CanvasWidget = {
              ...w,
              title: result.path,
              data: {
                ...w.data,
                file: {
                  ...w.data.file,
                  path: result.path,
                  fileHandle: result.fileHandle ?? w.data.file.fileHandle,
                  saveState: "synced",
                  savedSnapshot: w.data.content,
                  lastSavedAt: "just now",
                },
              },
            };
            syncWidgetUpsert(updated);
            return updated;
          }
          return w;
        })
      );
      notify(result.message);
    },
    [syncWidgetUpsert, notify]
  );

  const handleSaveAllModified = useCallback(async () => {
    const dirty = widgetsRef.current.filter(
      (w) =>
        (w.type === "markdown" || w.type === "code") &&
        w.data.file.saveState === "modified"
    );
    for (const w of dirty) {
      await handleSaveWidgetLocal(w.id, false);
    }
    const roomSaved = await forceSaveRoom();
    if (dirty.length === 0) {
      notify(roomSaved ? "Saved .tcanvas room snapshot" : "All local files synced");
    }
  }, [handleSaveWidgetLocal, notify]);

  // Auto-save debounce when enabled in Settings
  useEffect(() => {
    if (!room.autoSaveLocal) return;
    const dirty = widgets.filter(
      (w) =>
        (w.type === "markdown" || w.type === "code") &&
        w.data.file.saveState === "modified"
    );
    if (dirty.length === 0) return;
    const t = window.setTimeout(() => {
      dirty.forEach((w) => {
        void handleSaveWidgetLocal(w.id, false);
      });
    }, 650);
    return () => window.clearTimeout(t);
  }, [room.autoSaveLocal, widgets, handleSaveWidgetLocal]);

  // Spawn REAL CRDT-backed widgets
  const spawnWidgetFromFile = useCallback(
    async (opened: OpenedLocalFile, dropWorld?: { x: number; y: number }) => {
      const center = dropWorld ?? viewportCenterWorld();
      nextZRef.current += 1;
      const z = nextZRef.current;

      if (opened.kind === "image" && opened.dataUrl) {
        const x = Math.round(center.x - 190);
        const y = Math.round(center.y - 140);
        const created = await upsertRustWidget({
          x,
          y,
          width: 380,
          height: 280,
          z_index: z,
          kind: {
            Image: {
              title: opened.name,
              filename: opened.name,
              data_url: opened.dataUrl,
              pins: [],
            },
          },
        });
        const w: CanvasWidget = created
          ? rustWidgetToCanvas(created)
          : {
              id: generateUuid(),
              type: "image",
              title: opened.name,
              x,
              y,
              width: 380,
              height: 280,
              zIndex: z,
              syncScroll: false,
              scrollRatio: 0,
              topLine: 1,
              comments: [],
              data: {
                src: opened.dataUrl,
                filename: opened.name,
                naturalWidth: 640,
                naturalHeight: 420,
                pins: [],
              },
            };
        setWidgets((prev) => [...prev, w]);
        setSelectedId(w.id);
        notify(`Shared image ${opened.name}`);
        return;
      }

      if (opened.kind === "markdown") {
        const x = Math.round(center.x - 245);
        const y = Math.round(center.y - 175);
        const created = await upsertRustWidget({
          x,
          y,
          width: 495,
          height: 350,
          z_index: z,
          kind: {
            Text: {
              title: opened.path,
              file_path: opened.path,
              lines: opened.content.split("\n"),
              cursor_row: 0,
              cursor_col: 0,
            },
          },
        });
        const base = created
          ? rustWidgetToCanvas(created)
          : {
              id: generateUuid(),
              type: "markdown" as const,
              title: opened.path,
              x,
              y,
              width: 495,
              height: 350,
              zIndex: z,
              syncScroll: false,
              scrollRatio: 0,
              topLine: 1,
              comments: [],
              data: {
                content: opened.content,
                viewMode: "render" as const,
                file: {
                  path: opened.path,
                  isLocalOwner: true,
                  saveState: "synced" as const,
                  savedSnapshot: opened.content,
                  fileHandle: opened.fileHandle,
                },
              },
            };
        if (base.type === "markdown" && opened.fileHandle) {
          base.data.file.fileHandle = opened.fileHandle;
        }
        setWidgets((prev) => [...prev, base]);
        setSelectedId(base.id);
        notify(`Mounted ${opened.path} (⌘S writes directly to disk)`);
        return;
      }

      const x = Math.round(center.x - 260);
      const y = Math.round(center.y - 165);
      const created = await upsertRustWidget({
        x,
        y,
        width: 520,
        height: 330,
        z_index: z,
        kind: {
          Code: {
            title: opened.path,
            language: opened.language,
            file_path: opened.path,
            lines: opened.content.split("\n"),
            pinned_range: null,
          },
        },
      });
      const base = created
        ? rustWidgetToCanvas(created)
        : {
            id: generateUuid(),
            type: "code" as const,
            title: opened.path,
            x,
            y,
            width: 520,
            height: 330,
            zIndex: z,
            syncScroll: false,
            scrollRatio: 0,
            topLine: 1,
            comments: [],
            data: {
              language: opened.language,
              content: opened.content,
              startLine: 1,
              pinnedRange: null,
              file: {
                path: opened.path,
                isLocalOwner: true,
                saveState: "synced" as const,
                savedSnapshot: opened.content,
                fileHandle: opened.fileHandle,
              },
            },
          };
      if (base.type === "code" && opened.fileHandle) {
        base.data.file.fileHandle = opened.fileHandle;
      }
      setWidgets((prev) => [...prev, base]);
      setSelectedId(base.id);
      notify(`Mounted ${opened.path} (${opened.language})`);
    },
    [viewportCenterWorld, notify]
  );

  const handleMountWorkspacePath = useCallback(
    async (relPath: string) => {
      const read = await readWorkspaceFile(relPath);
      if (!read) {
        notify(`Could not read ${relPath}`);
        return;
      }
      const kind = classifyFileKind(relPath);
      await spawnWidgetFromFile({
        name: relPath.split("/").pop() || relPath,
        path: read.path,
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
        titleOverride ?? `shell · @${roomRef.current.userName || "local"}`;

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
        notify("Start `tcanvas-desktop` backend first to spawn a real PTY shell");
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
      nextZRef.current += 1;
      const title = titleOverride?.trim() || "notes.md";
      const initial = `# ${title.replace(/\.md$/i, "")}\n\n| Item | Owner | Status |\n| --- | --- | --- |\n| Sync | ${roomRef.current.userName} | Ready |\n\n- [ ] Add notes here (Ctrl+F aligns tables, ⌘S saves locally)\n`;
      const x = Math.round(center.x - 245 + (Math.random() * 36 - 18));
      const y = Math.round(center.y - 160 + (Math.random() * 36 - 18));

      const created = await upsertRustWidget({
        x,
        y,
        width: 495,
        height: 330,
        z_index: nextZRef.current,
        kind: {
          Text: {
            title,
            file_path: null,
            lines: initial.split("\n"),
            cursor_row: 0,
            cursor_col: 0,
          },
        },
      });

      const converted = created ? rustWidgetToCanvas(created) : null;
      const w: CanvasWidget =
        converted && converted.type === "markdown"
          ? {
              ...converted,
              data: {
                ...converted.data,
                viewMode: "render",
              },
            }
          : {
              id: generateUuid(),
              type: "markdown",
              title,
              x,
              y,
              width: 495,
              height: 330,
              zIndex: nextZRef.current,
              syncScroll: false,
              scrollRatio: 0,
              topLine: 1,
              comments: [],
              data: {
                content: initial,
                viewMode: "render",
                file: {
                  path: title,
                  isLocalOwner: true,
                  saveState: "scratch",
                  savedSnapshot: "",
                },
              },
            };
      setWidgets((prev) => [...prev, w]);
      setSelectedId(w.id);
    },
    [viewportCenterWorld]
  );

  const createCode = useCallback(async () => {
    const center = viewportCenterWorld();
    nextZRef.current += 1;
    const title = "scratch.rs";
    const initial = `// Double-click to edit · Click line numbers to pin for teammates\npub fn main() {\n    println!("Hello from TCanvas");\n}\n`;
    const x = Math.round(center.x - 250 + (Math.random() * 36 - 18));
    const y = Math.round(center.y - 130 + (Math.random() * 36 - 18));

    const created = await upsertRustWidget({
      x,
      y,
      width: 500,
      height: 260,
      z_index: nextZRef.current,
      kind: {
        Code: {
          title,
          language: "Rust",
          file_path: null,
          lines: initial.split("\n"),
          pinned_range: null,
        },
      },
    });
    const w: CanvasWidget = created
      ? rustWidgetToCanvas(created)
      : {
          id: generateUuid(),
          type: "code",
          title,
          x,
          y,
          width: 500,
          height: 260,
          zIndex: nextZRef.current,
          syncScroll: false,
          scrollRatio: 0,
          topLine: 1,
          comments: [],
          data: {
            language: "Rust",
            content: initial,
            startLine: 1,
            pinnedRange: null,
            file: {
              path: title,
              isLocalOwner: true,
              saveState: "scratch",
              savedSnapshot: "",
            },
          },
        };
    setWidgets((prev) => [...prev, w]);
    setSelectedId(w.id);
  }, [viewportCenterWorld]);

  const handlePickOsFile = useCallback(async () => {
    const opened = await pickOsFile();
    if (opened) {
      await spawnWidgetFromFile(opened);
    }
  }, [spawnWidgetFromFile]);

  const handleOpenFileMount = useCallback(() => {
    if (roomRef.current.isRustConnected) {
      setFilePickerOpen(true);
    } else {
      void handlePickOsFile();
    }
  }, [handlePickOsFile]);

  const handleDeleteWidget = useCallback((id: string) => {
    setWidgets((prev) => prev.filter((w) => w.id !== id));
    setSelectedId((cur) => (cur === id ? null : cur));
    void deleteRustWidget(id);
  }, []);

  const handleKillAllLocalShells = useCallback(async () => {
    const killed = await killRustPty();
    notify(
      killed > 0
        ? `Terminated ${killed} local shared shell(s)`
        : "No local shared shells running"
    );
  }, [notify]);

  const handleRequestHostShell = useCallback(async () => {
    const wid = await requestHostShell();
    notify(
      wid
        ? "Sent @host shared shell permission request to LAN room"
        : "Connect to Rust P2P backend first"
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
          notify(`Jumped to (${gx}, ${gy})`);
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
          notify("Detached from Follow mode");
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

      if (e.code === "Space") {
        e.preventDefault();
        setSpacePressed(true);
      } else if (e.key.toLowerCase() === "v") {
        setTool("select");
      } else if (e.key.toLowerCase() === "h") {
        setTool("pan");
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
    handleSaveWidgetLocal,
    handleKillAllLocalShells,
    fitAllWindows,
    notify,
  ]);

  // Global clipboard paste for images (Ctrl+V / ⌘V)
  useEffect(() => {
    const onPaste = async (e: ClipboardEvent) => {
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

  const handleCanvasPointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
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
      className="relative h-screen w-screen overflow-hidden bg-[#090B10]"
    >
      {/* Top Unified Glass Capsule HUDs */}
      <TopHud
        room={room}
        peers={peers}
        followingPeerId={followingPeerId}
        chatOpen={chatOpen}
        unreadChatCount={unreadChatCount}
        contentFontSize={contentFontSize}
        onChangeFontSize={(next) => {
          setContentFontSize(next);
          notify(`Font size: ${next}px`);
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
            notify(
              next
                ? "Auto-save to local disk enabled"
                : "Manual save (⌘S) mode enabled"
            );
            return { ...r, autoSaveLocal: next };
          })
        }
        onConnectPeerAddr={async (addr) => {
          const peerId = await connectPeerDirect(addr);
          notify(
            peerId
              ? `Connected to LAN peer at ${addr}`
              : `Failed to dial ${addr} (check token & port)`
          );
        }}
        onRequestHostShell={() => void handleRequestHostShell()}
        onKillAllLocalShells={() => void handleKillAllLocalShells()}
        onReconnectBackend={() => void connectToBackend()}
        onNotify={notify}
      />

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
          notify(`Authorized ${req.requesterName}'s shared shell`);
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
          notify(`Denied ${req.requesterName}'s shared shell request`);
        }}
      />

      {/* Infinite Unbounded 2D Canvas */}
      <div
        ref={gridRef}
        data-canvas-viewport="true"
        onPointerDown={handleCanvasPointerDown}
        onPointerMove={handleCanvasPointerMove}
        onPointerUp={handleCanvasPointerUp}
        style={{
          backgroundImage: `radial-gradient(circle, rgba(148, 163, 184, 0.16) 1px, transparent 1px)`,
          backgroundSize: `24px 24px`,
        }}
        className={`relative h-full w-full ${
          isPanMode ? "cursor-grab active:cursor-grabbing" : "cursor-default"
        }`}
      >
        {/* Empty Canvas Real Quick-Start Overlay (Zero Fake Data!) */}
        {widgets.length === 0 && (
          <div className="pointer-events-none fixed inset-0 z-10 flex items-center justify-center px-6">
            <div className="window-surface pointer-events-auto flex max-w-md flex-col items-center rounded-3xl px-7 py-6 text-center">
              <div className="mb-2 text-[15px] font-semibold text-slate-100">
                {room.isRustConnected
                  ? `Room #${room.token} is ready`
                  : "Waiting for local Rust backend"}
              </div>
              <p className="mb-5 text-[12.5px] leading-relaxed text-slate-400">
                {room.isRustConnected
                  ? `Connected to ${room.workspaceDir}. Spawn a real PTY shell, mount any project file for local disk sync, or drag & paste images anywhere on the infinite canvas.`
                  : "Start `cargo run -p tcanvas-desktop -- --room rust-p2p --name Alice` to enable live PTY shells, LAN P2P sync, and atomic local file saving."}
              </p>
              <div className="flex flex-wrap justify-center gap-2">
                <button
                  type="button"
                  onClick={() => void createTerminal()}
                  className="inner-pill flex h-8 cursor-pointer items-center gap-1.5 border-teal-400/40 bg-teal-500/12 px-3.5 text-[12px] font-medium text-teal-200 hover:bg-teal-500/20"
                >
                  <TerminalWindow size={14} />
                  <span>New Terminal</span>
                </button>
                <button
                  type="button"
                  onClick={handleOpenFileMount}
                  className="inner-pill flex h-8 cursor-pointer items-center gap-1.5 border-sky-400/40 bg-sky-500/12 px-3.5 text-[12px] font-medium text-sky-200 hover:bg-sky-500/20"
                >
                  <FolderOpen size={14} />
                  <span>Mount Project File</span>
                </button>
                <button
                  type="button"
                  onClick={() => void createMarkdown()}
                  className="inner-pill flex h-8 cursor-pointer items-center gap-1.5 border-violet-400/40 bg-violet-500/12 px-3.5 text-[12px] font-medium text-violet-200 hover:bg-violet-500/20"
                >
                  <FileText size={14} />
                  <span>New Markdown</span>
                </button>
              </div>
              <div className="font-mono-code mt-4 text-[11px] text-slate-500">
                Shortcuts: `:` TUI commands · `⌘K` palette · `WASD` pan · `⌘S` save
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
              headerActions = (
                <button
                  type="button"
                  onClick={() => {
                    setWidgets((prev) =>
                      prev.map((w) =>
                        w.id === widget.id && w.type === "terminal"
                          ? { ...w, data: { ...w.data, isLive: true } }
                          : w
                      )
                    );
                    setExternalScrollTargets((prev) => ({
                      ...prev,
                      [widget.id]: {
                        ratio: 1,
                        seq: (prev[widget.id]?.seq ?? 0) + 1,
                      },
                    }));
                  }}
                  className={`inner-pill font-mono-code flex cursor-pointer items-center gap-1.5 px-2 text-[10.5px] font-semibold ${
                    widget.data.isLive
                      ? "border-emerald-400/35 bg-emerald-500/12 text-emerald-300"
                      : "border-amber-400/35 bg-amber-500/12 text-amber-300"
                  }`}
                >
                  <span
                    className={`h-1.5 w-1.5 rounded-full ${
                      widget.data.isLive ? "bg-emerald-400" : "bg-amber-400"
                    }`}
                  />
                  <span>
                    {widget.data.isLive ? "LIVE" : `L${widget.topLine}`}
                  </span>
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
                        ? "Switch to Markdown source mode"
                        : "Switch to editable rendered Markdown mode"
                    }
                    className="inner-pill cursor-pointer px-2.5 text-[11px] font-medium text-slate-300 hover:text-slate-100"
                  >
                    {widget.data.viewMode === "render" ? "Render" : "Source"}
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
                  <span className="inner-pill font-mono-code flex items-center px-2 text-[10.5px] text-slate-300">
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
                    notify(`Saved ${widget.data.filename}`);
                  }}
                  className="inner-pill flex cursor-pointer items-center gap-1 px-2 text-[11px] font-medium text-slate-300 hover:text-slate-100"
                >
                  <DownloadSimple size={11} />
                  <span>Save</span>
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
                  const created = await addRustComment({
                    widget_id: widget.id,
                    author_color: selfColor,
                    anchor,
                    body,
                  });
                  if (created) {
                    const uiComment = rustCommentToUi(created);
                    setWidgets((prev) =>
                      prev.map((w) =>
                        w.id === widget.id &&
                        !w.comments.some((c) => c.id === uiComment.id)
                          ? { ...w, comments: [...w.comments, uiComment] }
                          : w
                      )
                    );
                  } else {
                    const localComment = {
                      id: generateUuid(),
                      authorId: roomRef.current.nodeId || "self",
                      authorName: roomRef.current.userName,
                      authorColor: selfColor,
                      anchor,
                      body,
                      createdAtMs: Date.now(),
                      resolved: false,
                    };
                    setWidgets((prev) =>
                      prev.map((w) =>
                        w.id === widget.id
                          ? { ...w, comments: [...w.comments, localComment] }
                          : w
                      )
                    );
                  }
                  notify("Comment added (content untouched)");
                }}
                onToggleResolveComment={async (commentId, resolved) => {
                  setWidgets((prev) =>
                    prev.map((w) =>
                      w.id === widget.id
                        ? {
                            ...w,
                            comments: w.comments.map((c) =>
                              c.id === commentId ? { ...c, resolved } : c
                            ),
                          }
                        : w
                    )
                  );
                  await resolveRustComment({
                    widget_id: widget.id,
                    comment_id: commentId,
                    resolved,
                  });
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
                  if (widget.type === "terminal") {
                    const prevT = ptyResizeDebounceRef.current[widget.id];
                    if (prevT) window.clearTimeout(prevT);
                    ptyResizeDebounceRef.current[widget.id] = window.setTimeout(
                      () => {
                        const cols = Math.max(24, Math.floor((width - 40) / 7.5));
                        const rows = Math.max(8, Math.floor((height - 64) / 20));
                        void resizeRustPty(widget.id, rows, cols);
                      },
                      140
                    );
                  }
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
                  void setWidgetSyncMode(widget.id, next);
                  notify(
                    next
                      ? `Sync Scroll ON for ${widget.title} (all peers follow scroll)`
                      : `Sync Scroll OFF for ${widget.title}`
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
                  notify(`Scrolled to ${p.label}`);
                }}
              >
                {widget.type === "terminal" && (
                  <TerminalWidget
                    widgetId={widget.id}
                    data={widget.data}
                    fontSize={contentFontSize}
                    externalScroll={extScroll}
                    onSendRawInput={(raw) => {
                      void sendRustPtyInput(widget.id, raw);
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
                                data: { ...w.data, isLive: isAtBottom },
                              }
                            : w
                        )
                      );
                      emitPresence(
                        widget.x + widget.width / 2,
                        widget.y + widget.height / 2,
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
                    onChangeContent={(content) =>
                      setWidgets((prev) =>
                        prev.map((w) => {
                          if (w.id !== widget.id || w.type !== "markdown")
                            return w;
                          const updated: CanvasWidget = {
                            ...w,
                            data: {
                              ...w.data,
                              content,
                              file: {
                                ...w.data.file,
                                saveState:
                                  w.data.file.saveState === "scratch"
                                    ? "scratch"
                                    : content === w.data.file.savedSnapshot
                                      ? "synced"
                                      : "modified",
                              },
                            },
                          };
                          syncWidgetUpsert(updated);
                          return updated;
                        })
                      )
                    }
                    onFormatTables={async () => {
                      const formatted = await formatMarkdownViaRust(
                        widget.data.content
                      );
                      if (!formatted) return;
                      setWidgets((prev) =>
                        prev.map((w) => {
                          if (w.id !== widget.id || w.type !== "markdown")
                            return w;
                          const updated: CanvasWidget = {
                            ...w,
                            data: {
                              ...w.data,
                              content: formatted,
                              file: {
                                ...w.data.file,
                                saveState:
                                  w.data.file.saveState === "scratch"
                                    ? "scratch"
                                    : "modified",
                              },
                            },
                          };
                          syncWidgetUpsert(updated);
                          return updated;
                        })
                      );
                      notify("Aligned Markdown tables (Ctrl+F)");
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
                        widget.x + widget.width / 2,
                        widget.y + widget.height / 2,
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
                    onChangeContent={(content) =>
                      setWidgets((prev) =>
                        prev.map((w) => {
                          if (w.id !== widget.id || w.type !== "code") return w;
                          const updated: CanvasWidget = {
                            ...w,
                            data: {
                              ...w.data,
                              content,
                              file: {
                                ...w.data.file,
                                saveState:
                                  w.data.file.saveState === "scratch"
                                    ? "scratch"
                                    : content === w.data.file.savedSnapshot
                                      ? "synced"
                                      : "modified",
                              },
                            },
                          };
                          syncWidgetUpsert(updated);
                          return updated;
                        })
                      )
                    }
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
                        notify(`Pinned lines L${range[0]}–L${range[1]} for room`);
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
                        widget.x + widget.width / 2,
                        widget.y + widget.height / 2,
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
                          const updated: CanvasWidget = {
                            ...w,
                            data: {
                              ...w.data,
                              pins: [
                                ...withoutSelf,
                                {
                                  id: `pin-${selfId}`,
                                  peerId: selfId,
                                  peerName: roomRef.current.userName,
                                  color: selfColor,
                                  nx,
                                  ny,
                                },
                              ],
                            },
                          };
                          syncWidgetUpsert(updated);
                          return updated;
                        })
                      );
                    }}
                  />
                )}
              </CanvasWindow>
            );
          })}

          {/* Real Remote Collaborator Cursors (always rendered ABOVE every widget!) */}
          {peers.map((peer) => (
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
                  stroke="#090b10"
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
        peers={peers}
        camera={camera}
        viewportWidth={viewport.w}
        viewportHeight={viewport.h}
        onJumpToPeer={(peer) => {
          panToWorldPoint(peer.worldX, peer.worldY);
          notify(`Jumped to ${peer.name} (${peer.activity})`);
        }}
      />

      {/* Bottom-Center Unified Glass Capsule Dock */}
      <BottomDock
        tool={tool}
        zoom={camera.zoom}
        onSetTool={setTool}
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
          const sent = await sendRustChat({ sender_color: selfColor, body });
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
        peers={peers}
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
          <div className="hud-capsule flex h-8 items-center px-3.5 text-[12px] font-medium text-slate-200">
            {toast}
          </div>
        </div>
      )}

      {/* Drag-and-Drop Local File Overlay */}
      {isDraggingFile && (
        <div className="pointer-events-none fixed inset-4 z-50 flex items-center justify-center rounded-3xl border-2 border-dashed border-teal-400/60 bg-teal-500/[0.06] backdrop-blur-xs">
          <div className="hud-capsule flex h-11 items-center gap-2 border-teal-400/50 px-5 text-[13px] font-medium text-teal-200">
            Drop Markdown, Code, or Image anywhere on the infinite canvas
          </div>
        </div>
      )}
    </main>
  );
}

export default App;
