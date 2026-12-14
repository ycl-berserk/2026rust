import type {CameraState, CanvasWidget} from "../types/workspace";
import { getBridgeBaseUrl, readWorkspaceFile, type RustWidget } from "./bridge.ts";
import { canvasWidgetToRustKind, rustWidgetToCanvas } from "./widgetCodec.ts";

export type DocumentWidget = Extract<CanvasWidget, {type: "markdown" | "code"}>;

export function isDocument(widget: CanvasWidget): widget is DocumentWidget {
  return widget.type === "markdown" || widget.type === "code";
}

// Scratchpads created before the very first room connection must not be
// silently published to whichever room the server happens to open next.
const offlineKey = () => "tcanvas.unassigned." + getBridgeBaseUrl();

export function loadOffline(): CanvasWidget[] {
  try {
    const data: RustWidget[] = JSON.parse(localStorage.getItem(offlineKey()) ?? "[]");
    return data.map(w => rustWidgetToCanvas(w));
  } catch { return []; }
}

export function saveOffline(widgets: CanvasWidget[]) {
  try {
    if (widgets.length === 0) localStorage.removeItem(offlineKey());
    else localStorage.setItem(offlineKey(), JSON.stringify(widgets.map(w => ({
      id: w.id, x: w.x, y: w.y, width: w.width, height: w.height, z_index: w.zIndex,
      kind: canvasWidgetToRustKind(w),
    }))));
    return true;
  } catch { return false; }
}

type View = {
  camera?: CameraState;
  selectedId?: string | null;
  autoSave?: boolean;
  widgets?: Record<string, {scroll: number; source: boolean}>;
};

export function readView(scope: string): View {
  try { return JSON.parse(localStorage.getItem(scope) ?? "{}") ?? {}; }
  catch { return {}; }
}

export function saveView(
  scope: string, camera: CameraState, selectedId: string | null, autoSave: boolean, widgets: CanvasWidget[]
) {
  if (!scope) return;
  const view: View = {camera, selectedId, autoSave,
    widgets: Object.fromEntries(widgets.filter(isDocument).map(w => [w.id, {
      scroll: w.scrollRatio, source: w.type === "markdown" && w.data.viewMode === "source",
    }]))};
  try {
    const json = JSON.stringify(view);
    if (localStorage.getItem(scope) !== json) localStorage.setItem(scope, json);
  } catch { /* Private browsing */ }
}

export function rememberMount(scope: string, id: string, path: string | null) {
  if (!scope) return;
  try {
    if (path) localStorage.setItem(scope + ".mount." + id, path);
    else localStorage.removeItem(scope + ".mount." + id);
  } catch { /* The in-memory binding still works. */ }
}

/** A peer's room file path alone never grants a local binding. Re-check only
 * documents explicitly mounted in this workspace by this browser. */
export async function verifyMount(scope: string, widget: DocumentWidget) {
  const path = widget.data.file.roomPath;
  if (!path || widget.data.file.fileHandle) return null;
  try {
    if (localStorage.getItem(scope + ".mount." + widget.id) !== path) return null;
  } catch { return null; }
  const read = await readWorkspaceFile(path);
  return read?.path === path ? read.content : null;
}

/** One timer per locally edited document. Repeated renders, including PTY
 * output and remote cursor movement, must not postpone unrelated writes. */
export class AutoSave {
  private timers = new Map<string, {content: string; started: number; timer: number}>();

  clear(id: string) {
    window.clearTimeout(this.timers.get(id)?.timer);
    this.timers.delete(id);
  }

  stop() {
    for (const id of this.timers.keys()) this.clear(id);
  }

  update(widgets: CanvasWidget[], save: (id: string) => void) {
    const keep = new Set<string>();
    for (const w of widgets) {
      if (!isDocument(w)) continue;
      const {file, content} = w.data;
      if (file.saveState !== "modified" || !file.isLocalOwner || !file.autoWrite) continue;
      keep.add(w.id);
      const pending = this.timers.get(w.id);
      if (pending?.content === content) continue;
      this.clear(w.id);
      const started = pending?.started ?? Date.now();
      const delay = Math.min(650, Math.max(0, started + 5000 - Date.now()));
      const timer = window.setTimeout(() => {
        this.clear(w.id);
        save(w.id);
      }, delay);
      this.timers.set(w.id, {content, started, timer});
    }
    for (const id of this.timers.keys()) if (!keep.has(id)) this.clear(id);
  }
}
