import type {
  CanvasWidget,
  TerminalLine,
  WidgetComment,
} from "../types/workspace";
import type {
  RustWidget,
  RustWidgetComment,
  RustWidgetKind,
} from "./bridge";

export function rustCommentToUi(c: RustWidgetComment): WidgetComment {
  return {
    id: c.id,
    authorId: c.author_id,
    authorName: c.author_name,
    authorColor: c.author_color,
    anchor: c.anchor ?? null,
    body: c.body,
    createdAtMs: c.created_at_ms,
    resolved: c.resolved,
  };
}

const PEER_COLORS = [
  "#2dd4bf",
  "#f59e0b",
  "#a78bfa",
  "#38bdf8",
  "#fb7185",
  "#34d399",
];

export function deterministicPeerColor(nodeId: string): string {
  let hash = 0;
  for (let i = 0; i < nodeId.length; i++) {
    hash = (hash * 31 + nodeId.charCodeAt(i)) | 0;
  }
  return PEER_COLORS[Math.abs(hash) % PEER_COLORS.length];
}

export function peerAvatarGradient(hex: string): string {
  return `linear-gradient(135deg, ${hex}cc, ${hex})`;
}

export function linesToTerminalLines(
  widgetId: string,
  lines: string[]
): TerminalLine[] {
  return lines.map((text, idx) => ({
    id: `${widgetId}-${idx}`,
    text,
    tone: text.includes("... ok")
      ? "ok"
      : text.toLowerCase().includes("error:") || text.includes("FAILED")
        ? "error"
        : text.includes("warning:")
          ? "warn"
          : "default",
  }));
}

/** Convert a Rust `tcanvas-core::Widget` into a frontend `CanvasWidget` */
export function rustWidgetToCanvas(
  rw: RustWidget,
  existing?: CanvasWidget
): CanvasWidget {
  const base = {
    id: rw.id,
    x: rw.x,
    y: rw.y,
    width: Math.max(240, rw.width),
    height: Math.max(160, rw.height),
    zIndex: rw.z_index,
    syncScroll: existing?.syncScroll ?? false,
    scrollRatio: existing?.scrollRatio ?? 0,
    topLine: existing?.topLine ?? 1,
    comments: (rw.comments ?? []).map(rustCommentToUi),
  };

  if ("Shell" in rw.kind) {
    const s = rw.kind.Shell;
    return {
      ...base,
      type: "terminal",
      title: s.title,
      data: {
        ownerName: s.owner_name,
        shellName: "shell",
        cwd: "",
        isLive: existing?.type === "terminal" ? existing.data.isLive : true,
        rustPtyId: rw.id,
        lines: linesToTerminalLines(rw.id, s.screen_lines),
      },
    };
  }

  if ("Code" in rw.kind) {
    const c = rw.kind.Code;
    const content = c.lines.join("\n");
    const prevFile = existing?.type === "code" ? existing.data.file : undefined;
    const savedSnapshot = prevFile?.savedSnapshot ?? content;
    const hasPath = Boolean(c.file_path);
    return {
      ...base,
      type: "code",
      title: c.title,
      data: {
        language: c.language,
        content,
        startLine: 1,
        pinnedRange: c.pinned_range ?? null,
        file: {
          path: c.file_path ?? c.title,
          isLocalOwner: true,
          saveState: hasPath
            ? content === savedSnapshot
              ? "synced"
              : "modified"
            : "scratch",
          savedSnapshot,
          fileHandle: prevFile?.fileHandle,
          lastSavedAt: prevFile?.lastSavedAt,
        },
      },
    };
  }

  if ("Image" in rw.kind) {
    const img = rw.kind.Image;
    return {
      ...base,
      type: "image",
      title: img.title,
      data: {
        src: img.data_url,
        filename: img.filename,
        naturalWidth: 640,
        naturalHeight: 420,
        pins: img.pins.map((p) => ({
          id: p.id,
          peerId: p.peer_id,
          peerName: p.peer_name,
          color: p.color,
          nx: p.nx / 10000,
          ny: p.ny / 10000,
        })),
      },
    };
  }

  const t = rw.kind.Text;
  const content = t.lines.join("\n");
  const prevFile = existing?.type === "markdown" ? existing.data.file : undefined;
  const savedSnapshot = prevFile?.savedSnapshot ?? content;
  const hasPath = Boolean(t.file_path);
  return {
    ...base,
    type: "markdown",
    title: t.title,
    data: {
      content,
      viewMode:
        existing?.type === "markdown" ? existing.data.viewMode : "render",
      file: {
        path: t.file_path ?? t.title,
        isLocalOwner: true,
        saveState: hasPath
          ? content === savedSnapshot
            ? "synced"
            : "modified"
          : "scratch",
        savedSnapshot,
        fileHandle: prevFile?.fileHandle,
        lastSavedAt: prevFile?.lastSavedAt,
      },
    },
  };
}

/** Convert a frontend `CanvasWidget` back into a Rust `WidgetKind` for CRDT sync */
export function canvasWidgetToRustKind(w: CanvasWidget): RustWidgetKind {
  if (w.type === "terminal") {
    return {
      Shell: {
        title: w.title,
        owner_node_id: "",
        owner_name: w.data.ownerName,
        screen_lines: w.data.lines.map((l) => l.text),
      },
    };
  }
  if (w.type === "code") {
    return {
      Code: {
        title: w.title,
        language: w.data.language,
        file_path: w.data.file.saveState === "scratch" ? null : w.data.file.path,
        lines: w.data.content.split("\n"),
        pinned_range: w.data.pinnedRange,
      },
    };
  }
  if (w.type === "image") {
    return {
      Image: {
        title: w.title,
        filename: w.data.filename,
        data_url: w.data.src,
        pins: w.data.pins.map((p) => ({
          id: p.id,
          peer_id: p.peerId,
          peer_name: p.peerName,
          color: p.color,
          nx: Math.round(p.nx * 10000),
          ny: Math.round(p.ny * 10000),
        })),
      },
    };
  }
  return {
    Text: {
      title: w.title,
      file_path: w.data.file.saveState === "scratch" ? null : w.data.file.path,
      lines: w.data.content.split("\n"),
      cursor_row: 0,
      cursor_col: 0,
    },
  };
}
