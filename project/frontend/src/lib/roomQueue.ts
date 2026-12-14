import {
  deleteRustWidget,
  moveResizeRustWidget,
  upsertRustWidget,
  type RustWidget,
} from "./bridge.ts";
import { generateUuid } from "./platform.ts";
import { canvasWidgetToRustKind } from "./widgetCodec.ts";
import type { CanvasWidget } from "../types/workspace";

type Layout = Parameters<typeof moveResizeRustWidget>[0];
type Edit = Parameters<typeof upsertRustWidget>[0] & { id: string };
type Pending = { edit?: Edit; layout?: Layout; remove?: boolean };

function geometry(w: CanvasWidget): Layout {
  return {id: w.id, x: Math.round(w.x), y: Math.round(w.y),
    width: Math.round(w.width), height: Math.round(w.height), z_index: w.zIndex};
}

function content({kind}: Edit | RustWidget) {
  if ("Text" in kind) return kind.Text.lines.join("\n");
  if ("Code" in kind) return kind.Code.lines.join("\n");
}

function draft(edit: Edit): RustWidget {
  return {...edit, z_index: edit.z_index ?? 1, updated_ts: 0, updated_by: ""};
}

/** Each room has its own outbox. Preserve pending payloads until their requests
 * succeed. A single writer per widget prevents out-of-order saves and deletes. */
export class RoomQueue {
  private readonly queued = new Map<string, Pending>();
  private readonly sending = new Map<string, Promise<boolean>>();
  private readonly timers = new Map<string, number>();
  private readonly since = new Map<string, number>();
  private readonly base = new Map<string, string>();
  private readonly lastWritten = new Map<string, string>();
  private active = true;
  private storageFailed = false;
  private readonly key: string;
  private readonly onPending: (count: number) => void;
  private readonly warn: (message: string) => void;
  private readonly onConflict: (recovered: RustWidget) => void;

  constructor(
    key: string,
    onPending: (count: number) => void,
    warn: (message: string) => void,
    onConflict: (recovered: RustWidget) => void,
  ) {
    this.key = key;
    this.onPending = onPending;
    this.warn = warn;
    this.onConflict = onConflict;
    try {
      const items: [string, Pending][] = JSON.parse(localStorage.getItem(key) ?? "[]");
      for (const [id, item] of items) {
        this.queued.set(id, item);
        this.lastWritten.set(id, JSON.stringify(item));
      }
    } catch {
      this.warn("Cannot read offline drafts in this browser.");
    }
    this.onPending(this.queued.size);
  }

  private persist() {
    try {
      // Acknowledging a write in one browser tab must not clear other tabs'
      // pending edits, including a newer edit to the same document.
      const old: [string, Pending][] = JSON.parse(localStorage.getItem(this.key) ?? "[]");
      const merged = new Map(old);
      for (const [id, payload] of this.lastWritten) {
        if (!this.queued.has(id) && payload === JSON.stringify(merged.get(id))) merged.delete(id);
      }
      for (const [id, item] of this.queued) {
        if (this.lastWritten.get(id) !== JSON.stringify(item)) merged.set(id, item);
      }
      if (merged.size) localStorage.setItem(this.key, JSON.stringify([...merged]));
      else localStorage.removeItem(this.key);
      this.lastWritten.clear();
      for (const [id, item] of this.queued) this.lastWritten.set(id, JSON.stringify(item));
      this.storageFailed = false;
    } catch {
      if (!this.storageFailed) queueMicrotask(() => this.warn("Draft cache full. Keep this page open until synced."));
      this.storageFailed = true;
    }
    queueMicrotask(() => { if (this.active) this.onPending(this.queued.size); });
  }

  pause() {
    this.active = false;
    for (const timer of this.timers.values()) window.clearTimeout(timer);
    this.timers.clear();
  }

  resume() {
    this.active = true;
    this.onPending(this.queued.size);
    void this.flush();
  }

  get hasPending() { return this.queued.size > 0; }

  /** Incoming events may be echoes of an older local save. Keep subsequent edits visible. */
  incoming(remote: RustWidget): RustWidget | null {
    const pending = this.queued.get(remote.id);
    if (pending?.remove) return null;
    const text = content(remote);
    if (text !== undefined) this.base.set(remote.id, text);
    return {...remote, kind: pending?.edit?.kind ?? remote.kind, ...pending?.layout};
  }

  snapshot(rows: RustWidget[]) {
    const merged = new Map<string, RustWidget>();
    for (const remote of rows) {
      const item = this.incoming(remote);
      if (item) merged.set(item.id, item);
    }
    for (const [id, pending] of this.queued) {
      if (pending.edit && !merged.has(id)) merged.set(id, {...draft(pending.edit), ...pending.layout});
      if (!pending.edit && !this.sending.has(id) && !rows.some(row => row.id === id)) {
        this.queued.delete(id);
        this.persist();
      }
    }
    return [...merged.values()];
  }

  hasLayout(id: string) { return Boolean(this.queued.get(id)?.layout); }

  edit(w: CanvasWidget) {
    const item = this.queued.get(w.id) ?? {};
    if (item.remove) return;
    const base = item.edit ? item.edit.base_content : this.base.get(w.id);
    item.edit = {...geometry(w), kind: canvasWidgetToRustKind(w), base_content: base};
    this.queued.set(w.id, item);
    this.persist();
    this.schedule(w.id, 150);
  }

  move(w: CanvasWidget) {
    const item = this.queued.get(w.id) ?? {};
    if (item.remove) return;
    item.layout = geometry(w);
    this.queued.set(w.id, item);
    this.persist();
    this.schedule(w.id, 80);
  }

  remove(id: string) {
    this.queued.set(id, {remove: true});
    this.persist();
    this.schedule(id, 0);
  }

  deleted(id: string) {
    const item = this.queued.get(id);
    if (item?.edit) this.recover(id, item.edit);
    this.queued.delete(id);
    this.base.delete(id);
    this.persist();
  }

  private recover(id: string, edit: Edit) {
    const kind = structuredClone(edit.kind);
    const file = "Text" in kind ? kind.Text : "Code" in kind ? kind.Code : null;
    if (file) {
      file.title += " (recovered)";
      file.file_path = null;
    }
    const copy = {...edit, id: generateUuid(), kind, base_content: undefined, x: edit.x + 48, y: edit.y + 48};
    this.queued.delete(id);
    this.queued.set(copy.id, {edit: copy});
    this.persist();
    this.schedule(copy.id, 150);
    this.onConflict(draft(copy));
  }

  private schedule(id: string, ms: number) {
    if (!this.active) return;
    window.clearTimeout(this.timers.get(id));
    const start = this.since.get(id) ?? Date.now();
    this.since.set(id, start);
    const wait = ms > 1000 ? ms : Math.min(ms, Math.max(0, start + 800 - Date.now()));
    this.timers.set(id, window.setTimeout(() => void this.send(id), wait));
  }

  private async send(id: string): Promise<boolean> {
    window.clearTimeout(this.timers.get(id));
    this.timers.delete(id);
    this.since.delete(id);
    const running = this.sending.get(id);
    if (running) return running;
    if (!this.active) return false;
    const task = this.drain(id);
    this.sending.set(id, task);
    try {
      const ok = await task;
      if (!ok && this.active && this.queued.has(id)) {
        this.warn("Room sync failed. Retrying queued changes…");
        this.schedule(id, 3500);
      }
      return ok;
    } finally {
      this.sending.delete(id);
    }
  }

  private async drain(id: string) {
    while (this.active) {
      const item = this.queued.get(id);
      if (!item) return true;
      const {edit, layout, remove} = item;
      if (remove) {
        if (!await deleteRustWidget(id)) return false;
        this.base.delete(id);
      } else if (edit) {
        let conflict = false;
        const saved = await upsertRustWidget(edit, () => { conflict = true; });
        if (item !== this.queued.get(id)) continue;
        if (!saved) {
          if (conflict && item.edit && edit.base_content !== undefined) this.recover(id, item.edit);
          return false;
        }
        const text = content(saved);
        if (text !== undefined) this.base.set(id, text);
        if (item.edit === edit) delete item.edit;
        else if (item.edit) item.edit.base_content = text;
      } else if (layout) {
        if (!await moveResizeRustWidget(layout)) return false;
        if (item.layout === layout) delete item.layout;
      }
      if (item === this.queued.get(id) && !item.edit && !item.layout) this.queued.delete(id);
      this.persist();
    }
    return false;
  }

  async flush() {
    const results = await Promise.all([...this.queued.keys()].map(id => this.send(id)));
    return results.every(Boolean) && !this.hasPending;
  }
}
