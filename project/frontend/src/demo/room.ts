import type {
  LocalRoom, RustBackendEvent, RustWidget, RustWidgetKind, RustWidgetComment,
  RustVectorStroke, RustFullState, WidgetChange, RustCanvasPixel,
} from "../lib/bridge.ts";
import { applyWidgetChange, content, revisionOf } from "../lib/widgetPatch.ts";
import { emitPtyRawBytes } from "../lib/ptyBus.ts";
import { DemoTerminal } from "./terminal.ts";

const node = "playground";
const user = "访客";
type Coordinates = Pick<RustWidget, "x" | "y" | "width" | "height">;
type Listener = (event: RustBackendEvent) => void;
const success = { ok: true };

function encode(text: string) {
  let binary = "";
  for (const b of new TextEncoder().encode(text)) binary += String.fromCharCode(b);
  return btoa(binary);
}

/** A fresh room per page load. No network, filesystem or process transport. */
export class Playground implements LocalRoom {
  readonly camera: LocalRoom["camera"];
  private revision = 0;
  private widgets = new Map<string, RustWidget>();
  private terminals = new Map<string, DemoTerminal>();
  private strokes = new Map<string, RustVectorStroke>();
  private pixels = new Map<string, RustCanvasPixel>();
  private listeners = new Set<Listener>();

  constructor(width: number, height: number, source: string) {
    const compact = width < 740 && height > width;
    const w = compact ? 400 : 1100;
    const h = compact ? 630 : 658;
    const zoom = Math.max(0.2, Math.min(1.12, (width - (compact ? 28 : 76)) / w, (height - (compact ? 194 : 154)) / h));
    this.camera = { x: (width - w * zoom) / 2, y: (height - h * zoom) / 2, zoom };

    const note = [
      "## 试试这张画布", "",
      "- [ ] 点击翠鸟图片，标出你想讨论的位置",
      "- [ ] 点代码行号，再点窗口右上角的评论按钮",
      "- [ ] 改一行笔记，在终端输入 `cat notes.md`",
    ];
    const layout = (x: number, y: number, width: number, height: number, row: number) =>
      compact ? {x: 0, y: row * 326, width: 400, height: 304} : {x, y, width, height};
    this.put("terminal", layout(0, 0, 554, 294, 3), this.shell("terminal"));
    this.put("image", layout(580, 0, 520, 344, 1), {
      Image: { title: "kingfisher.png", filename: "kingfisher.png", data_url: "../assets/bilateral.png", pins: [] },
    });
    this.put("code", layout(0, 318, 554, 340, 2), {
      Code: {title: "denoise.py", language: "Python", lines: source.trimEnd().split("\n"), pinned_range: [8, 9]},
    });
    this.put("notes", layout(580, 368, 520, 290, 0), {
      Text: {title: "notes.md", lines: note, cursor_row: 0, cursor_col: 0},
    });
  }

  private version() {
    return {updated_by: node, updated_ts: ++this.revision};
  }

  private put(id: string, box: Coordinates, kind: RustWidgetKind, z?: number) {
    const {x, y, width, height} = box;
    const widget: RustWidget = {
      id, x, y, width, height, kind, ...this.version(),
      z_index: z ?? 1 + Math.max(0, ...Array.from(this.widgets.values(), w => w.z_index)),
      comments: this.widgets.get(id)?.comments ?? [],
    };
    this.widgets.set(id, widget);
    this.emit({type: "widget_upsert", widget});
    return widget;
  }

  private shell(id: string): RustWidgetKind {
    const term = new DemoTerminal(name => {
      const doc = this.widgets.get(name === "notes.md" ? "notes" : "code");
      return doc && content(doc);
    });
    this.terminals.set(id, term);
    return {Shell: {title: "模拟终端", owner_node_id: node, owner_name: user, screen_lines: []}};
  }

  private session(id: string) {
    const active = this.terminals.has(id);
    return {state: active ? "running" as const : "exited" as const,
      host: user, session_id: active ? id : null};
  }

  private end(id: string) {
    if (!this.terminals.delete(id)) return false;
    this.emit({type: "pty_output", widget_id: id, lines: ["模拟终端已退出。"]});
    this.emit({type: "shell_status", widget_id: id, ...this.session(id)});
    return true;
  }

  snapshot(): RustFullState {
    return {
      status: {
        node_id: node, user_name: user, name_set: true, is_local: true,
        room_token: "demo", workspace_dir: ".", web_bind: "", web_port: 0, tcp_port: 0, peers: [],
      },
      widgets: [...this.widgets.values()], presences: [],
      pixels: [...this.pixels.values()], strokes: [...this.strokes.values()],
      shell_sessions: Object.fromEntries(Array.from(this.terminals.keys(), id => [id, this.session(id)])),
    };
  }

  subscribe(listener: Listener) {
    this.listeners.add(listener);
    listener({type: "presence_session", node_id: node, session_id: node, peers: [], presences: []});
    return () => this.listeners.delete(listener);
  }

  private emit(event: RustBackendEvent) {
    for (const listener of this.listeners) listener(event);
  }

  // Match the real client's ordered acknowledgements. Only content edits change
  // a document revision, so a drag or comment never invalidates a pending edit.
  post(path: string, body: unknown): unknown {
    switch (path) {
      case "/api/widget/upsert": {
        const w = body as RustWidget;
        return this.put(w.id ?? crypto.randomUUID(), w, w.kind, w.z_index);
      }
      case "/api/widget/patch": {
        const {id, change} = body as {id: string; change: WidgetChange};
        const old = this.widgets.get(id);
        if (!old) return null;
        const kind = applyWidgetChange(old.kind, change);
        if (!kind) return null;
        const revision = this.version();
        this.widgets.set(id, {...old, ...revision, kind});
        this.emit({type: "widget_patch", id, change, base: revisionOf(old)!, revision});
        return revision;
      }
      case "/api/widget/move_resize": {
        const box = body as Coordinates & {id: string; z_index: number};
        const old = this.widgets.get(box.id);
        if (old) {
          this.widgets.set(box.id, {...old, ...box});
          this.emit({type: "widget_move_resize", ...box});
        }
        return success;
      }
      case "/api/widget/delete": {
        const {id} = body as {id: string};
        this.terminals.delete(id);
        this.widgets.delete(id);
        this.emit({type: "widget_delete", id});
        return success;
      }
      case "/api/comment/add": {
        const {widget_id, anchor, body: text, author_color} = body as {
          widget_id: string; anchor: string | null; body: string; author_color: string;
        };
        const w = this.widgets.get(widget_id);
        if (!w) return null;
        const comment: RustWidgetComment = {
          id: crypto.randomUUID(), author_id: node, author_name: user, author_color,
          anchor, body: text, created_at_ms: Date.now(), resolved: false,
        };
        this.widgets.set(w.id, {...w, comments: [...w.comments ?? [], comment]});
        this.emit({type: "comment_added", widget_id, comment});
        return comment;
      }
      case "/api/comment/resolve": {
        const req = body as {widget_id: string; comment_id: string; resolved: boolean};
        const w = this.widgets.get(req.widget_id);
        if (!w) return null;
        const comments = w.comments?.map(c => c.id === req.comment_id ? {...c, resolved: req.resolved} : c);
        this.widgets.set(w.id, {...w, comments});
        this.emit({type: "comment_resolved", ...req});
        return success;
      }
      case "/api/canvas/stroke/upsert": {
        const stroke = {...body as RustVectorStroke, ...this.version()};
        stroke.id ??= crypto.randomUUID();
        this.strokes.set(stroke.id, stroke);
        this.emit({type: "stroke_upsert", stroke});
        return {id: stroke.id};
      }
      case "/api/canvas/stroke/delete": {
        const {id} = body as {id: string};
        this.strokes.delete(id);
        this.emit({type: "stroke_delete", id});
        return success;
      }
      case "/api/canvas/pixels": {
        const {pixels} = body as {pixels: RustCanvasPixel[]};
        for (const p of pixels) {
          const key = p.x + "," + p.y;
          if (p.color) this.pixels.set(key, p);
          else this.pixels.delete(key);
        }
        this.emit({type: "pixels_updated", pixels});
        return success;
      }
      case "/api/canvas/clear":
        this.pixels.clear();
        this.strokes.clear();
        this.emit({type: "state_snapshot", widgets: [...this.widgets.values()], pixels: [], strokes: []});
        return success;
      case "/api/pty/spawn": {
        const id = crypto.randomUUID();
        const w = this.put(id, body as Coordinates, this.shell(id));
        this.emit({type: "shell_status", widget_id: id, ...this.session(id)});
        return w;
      }
      case "/api/pty/history": {
        const {widget_id: id} = body as {widget_id: string};
        const shell = this.terminals.get(id);
        return shell ? {session_id: id, data_b64: encode(shell.history)} : null;
      }
      case "/api/pty/input": {
        const {widget_id: id, session_id, data} = body as {widget_id: string; session_id: string; data: string};
        const shell = this.terminals.get(id);
        if (!shell || id !== session_id) return null;
        emitPtyRawBytes(id, new TextEncoder().encode(shell.write(data)), id, false);
        if (shell.closed) this.end(id);
        return success;
      }
      case "/api/pty/kill": {
        const {widget_id} = body as {widget_id?: string};
        const ids = widget_id ? [widget_id] : [...this.terminals.keys()];
        return {ok: true, killed: ids.filter(id => this.end(id)).length};
      }
      case "/api/pty/resize":
      case "/api/presence":
        return success;
      default:
        return null;
    }
  }
}
