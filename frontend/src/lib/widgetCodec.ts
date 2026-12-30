import type {
  CanvasWidget,
  LocalFileBinding,
  TerminalLine,
  WidgetComment,
} from "../types/workspace";
import type {
  RustImagePin,
  RustWidget,
  RustWidgetComment,
  RustWidgetKind,
} from "./bridge";
import { linesFromText, textFromLines } from "./widgetPatch.ts";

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
  lines: string[],
  start = 0,
): TerminalLine[] {
  return lines.map((text, idx) => ({
    id: `${widgetId}-${start + idx}`,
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

export function patchTerminalLines(
  id: string, prior: TerminalLine[], from: number, to: number, lines: string[],
) {
  const next = prior.slice(0, from).concat(linesToTerminalLines(id, lines, from));
  const shift = next.length - to;
  for (let i = to; i < prior.length; i++) {
    next.push(shift ? {...prior[i], id: `${id}-${i + shift}`} : prior[i]);
  }
  return next;
}

function uiPin(p: RustImagePin) {
  return {
    id: p.id, peerId: p.peer_id, peerName: p.peer_name, color: p.color,
    nx: p.nx / 10000, ny: p.ny / 10000,
  };
}

/** Only merge fields covered by a content event. A concurrent resize, comment,
 * local file handle or view mode must survive the edit. */
export function updateWidgetContent(w: CanvasWidget, kind: RustWidgetKind): CanvasWidget {
  if (w.type === "image" && "Image" in kind) {
    return {...w, data: {...w.data, pins: kind.Image.pins.map(uiPin)}};
  }
  if (w.type === "markdown" && "Text" in kind) {
    const content = textFromLines(kind.Text.lines);
    if (content === w.data.content) return w;
    const file = documentBinding(w.title, w.data.file.roomPath, content, w.data.file);
    return {...w, data: {...w.data, content, file}};
  }
  if (w.type === "code" && "Code" in kind) {
    const content = textFromLines(kind.Code.lines);
    const pinnedRange = kind.Code.pinned_range ?? null;
    if (content === w.data.content && String(pinnedRange) === String(w.data.pinnedRange)) return w;
    const file = content === w.data.content ? w.data.file
      : documentBinding(w.title, w.data.file.roomPath, content, w.data.file);
    return {...w, data: {...w.data, content, file, pinnedRange}};
  }
  return w;
}

export function documentBinding(
  title: string, roomPath: string | null, content: string, previous?: LocalFileBinding,
): LocalFileBinding {
  if (!previous || previous.roomPath !== roomPath) {
    return {
      path: roomPath ?? title,
      roomPath,
      isLocalOwner: false,
      saveState: roomPath ? "unverified" : "scratch",
      savedSnapshot: "",
    };
  }
  if (!previous.isLocalOwner) return previous;
  return {
    ...previous,
    saveState: previous.savedSnapshot === content ? "synced" : "modified",
    autoWrite: false,
  };
}

export function editBinding(file: LocalFileBinding, content: string): LocalFileBinding {
  if (!file.isLocalOwner) return file;
  const modified = content !== file.savedSnapshot;
  return { ...file, saveState: modified ? "modified" : "synced", autoWrite: modified };
}

export function acknowledgeFile(
  file: LocalFileBinding, sent: string, current: string, path: string, fileHandle?: FileSystemFileHandle,
): LocalFileBinding {
  return {
    ...file, path, fileHandle, isLocalOwner: true, savedSnapshot: sent,
    saveState: sent === current ? "synced" : "modified",
    autoWrite: sent !== current && file.autoWrite,
    lastSavedAt: "just now",
  };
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
        atBottom: existing?.type === "terminal" ? existing.data.atBottom : true,
        session: existing?.type === "terminal" ? existing.data.session
          : { state: "snapshot", host: s.owner_name, session_id: null },
        rustPtyId: rw.id,
        lines: linesToTerminalLines(rw.id, s.screen_lines),
      },
    };
  }

  if ("Code" in rw.kind) {
    const c = rw.kind.Code;
    const content = textFromLines(c.lines);
    const prevFile = existing?.type === "code" ? existing.data.file : undefined;
    return {
      ...base,
      type: "code",
      title: c.title,
      data: {
        language: c.language,
        content,
        startLine: 1,
        pinnedRange: c.pinned_range ?? null,
        file: existing?.type === "code" && existing.data.content === content && prevFile?.roomPath === (c.file_path ?? null)
          ? prevFile
          : documentBinding(c.title, c.file_path ?? null, content, prevFile),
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
        pins: img.pins.map(uiPin),
      },
    };
  }

  const t = rw.kind.Text;
  const content = textFromLines(t.lines);
  const prevFile = existing?.type === "markdown" ? existing.data.file : undefined;
  return {
    ...base,
    type: "markdown",
    title: t.title,
    data: {
      content,
      viewMode:
        existing?.type === "markdown" ? existing.data.viewMode : "render",
      file: existing?.type === "markdown" && existing.data.content === content && prevFile?.roomPath === (t.file_path ?? null)
          ? prevFile
          : documentBinding(t.title, t.file_path ?? null, content, prevFile),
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
        file_path: w.data.file.roomPath,
        lines: linesFromText(w.data.content),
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
      file_path: w.data.file.roomPath,
      lines: linesFromText(w.data.content),
      cursor_row: 0,
      cursor_col: 0,
    },
  };
}
