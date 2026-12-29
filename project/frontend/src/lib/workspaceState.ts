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

type Scratchpad = {widget: CanvasWidget; payload: string; content?: string};
let scratch: {storage: Storage; key: string; legacy: string | null; slots: Map<string, Scratchpad>} | undefined;

export function loadOffline(): CanvasWidget[] {
  try {
    const key = offlineKey();
    const legacy = localStorage.getItem(key);
    const data: RustWidget[] = JSON.parse(legacy ?? "[]");
    const widgets = new Map(data.map(w => [w.id, rustWidgetToCanvas(w)]));
    const slots = new Map<string, Scratchpad>();
    for (let i = 0; i < localStorage.length; i++) {
      const slot = localStorage.key(i);
      if (!slot?.startsWith(key + ".item.")) continue;
      const payload = localStorage.getItem(slot);
      if (!payload) continue;
      const widget = rustWidgetToCanvas(JSON.parse(payload));
      widgets.set(widget.id, widget);
      slots.set(widget.id, {widget, payload, content: isDocument(widget) ? widget.data.content : undefined});
    }
    scratch = {storage: localStorage, key, legacy, slots};
    return [...widgets.values()];
  } catch { return []; }
}

export function saveOffline(widgets: CanvasWidget[]) {
  try {
    const key = offlineKey();
    if (scratch?.key !== key || scratch.storage !== localStorage) loadOffline();
    if (!scratch || scratch.key !== key || scratch.storage !== localStorage) return false;
    const {slots, legacy} = scratch;
    const keep = new Set<string>();
    for (const w of widgets) {
      keep.add(w.id);
      const old = slots.get(w.id);
      const content = isDocument(w) ? w.data.content : undefined;
      if (old?.widget === w && old.content === content) continue;
      const payload = JSON.stringify({
        id: w.id, x: w.x, y: w.y, width: w.width, height: w.height, z_index: w.zIndex,
        kind: canvasWidgetToRustKind(w),
      });
      if (old?.payload !== payload) {
        const slot = key + ".item." + w.id;
        const current = localStorage.getItem(slot) ?? null;
        // Do not overwrite another tab's newer copy.
        if (current !== payload && current !== (old?.payload ?? null)) return false;
        if (current !== payload) localStorage.setItem(slot, payload);
      }
      slots.set(w.id, {widget: w, payload, content});
    }
    // Complete migration only after every new record is durable. Interrupted
    // migrations load both formats, with the newer per-window records winning.
    if (legacy && localStorage.getItem(key) === legacy) {
      localStorage.removeItem(key);
      scratch.legacy = null;
    }
    for (const [id, old] of slots) {
      if (keep.has(id)) continue;
      const slot = key + ".item." + id;
      if (localStorage.getItem(slot) === old.payload) localStorage.removeItem(slot);
      slots.delete(id);
    }
    return true;
  } catch { return false; }
}

type View = {
  camera?: CameraState;
  selectedId?: string | null;
  autoSave?: boolean;
  widgets?: Record<string, {scroll: number; source: boolean}>;
};

type ViewHeader = View & {documentIds?: string[]};
type ScrollView = {scroll: number; source: boolean};
let lastView: {storage: Storage; scope: string; header: ViewHeader; docs: Map<string, ScrollView>} | undefined;

export function readView(scope: string): View {
  try {
    const {documentIds, ...view}: ViewHeader = JSON.parse(localStorage.getItem(scope) ?? "{}") ?? {};
    if (documentIds) {
      view.widgets = {};
      for (const id of documentIds) {
        const value = localStorage.getItem(scope + ".scroll." + id);
        if (value) view.widgets[id] = JSON.parse(value);
      }
    }
    return view;
  }
  catch { return {}; }
}

export function saveView(
  scope: string, camera: CameraState, selectedId: string | null, autoSave: boolean, widgets: CanvasWidget[]
) {
  if (!scope) return;
  try {
    const prior = lastView?.scope === scope && lastView.storage === localStorage ? lastView : undefined;
    const header: ViewHeader = prior?.header ?? JSON.parse(localStorage.getItem(scope) ?? "{}") ?? {};
    const docs = new Map<string, ScrollView>();
    for (const w of widgets) {
      if (!isDocument(w)) continue;
      const old = prior?.docs.get(w.id);
      const source = w.type === "markdown" && w.data.viewMode === "source";
      if (old?.scroll === w.scrollRatio && old.source === source) {
        docs.set(w.id, old);
        continue;
      }
      const value = {scroll: w.scrollRatio, source};
      const key = scope + ".scroll." + w.id;
      const json = JSON.stringify(value);
      if (localStorage.getItem(key) !== json) localStorage.setItem(key, json);
      docs.set(w.id, value);
    }
    const ids = header.documentIds ?? [];
    const previous = header.camera;
    let next = header;
    if (!previous || previous.x !== camera.x || previous.y !== camera.y || previous.zoom !== camera.zoom ||
        header.selectedId !== selectedId || header.autoSave !== autoSave || !header.documentIds ||
        ids.length !== docs.size || ids.some(id => !docs.has(id))) {
      next = {camera: {...camera}, selectedId, autoSave, documentIds: [...docs.keys()]};
      localStorage.setItem(scope, JSON.stringify(next));
      for (const id of ids) if (!docs.has(id)) localStorage.removeItem(scope + ".scroll." + id);
    }
    lastView = {storage: localStorage, scope, header: next, docs};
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
  // Reconnecting an existing mount must keep the original disk revision.
  // Otherwise a concurrent external edit would become the expected content
  // of a queued autosave and be silently overwritten.
  if (!path || widget.data.file.fileHandle || widget.data.file.isLocalOwner) return null;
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
