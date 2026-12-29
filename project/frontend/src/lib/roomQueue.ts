import {
  deleteRustWidget,
  moveResizeRustWidget,
  patchRustWidget,
  upsertRustWidget,
  type Revision,
  type RustImagePin,
  type RustWidget,
  type WidgetPatch,
} from "./bridge.ts";
import {
  applyWidgetChange, content, documentChange, linesFromText, newer, revisionOf, sameRevision, withPin,
  type VersionedKind,
} from "./widgetPatch.ts";
import { generateUuid } from "./platform.ts";
import { textDiff } from "./textDiff.ts";
import { canvasWidgetToRustKind } from "./widgetCodec.ts";
import type { CanvasWidget } from "../types/workspace";

type Layout = Parameters<typeof moveResizeRustWidget>[0];
type Edit = Parameters<typeof upsertRustWidget>[0] & { id: string; base?: Revision };
type Pending = { edit?: Edit; layout?: Layout; pin?: RustImagePin; remove?: boolean };
type Stored = {key: string; payload: string; base?: string; delta?: string};

// Keep the first large draft as an immutable, self-contained checkpoint. Each
// subsequent save atomically replaces one small delta, never a chain of edits.
// Recovery is independent of the current room revision and the network.
const deltaKey = (key: string) => "delta." + key;

function checkpoint(key: string, payload: string, item: Pending): Stored {
  const text = item.edit && item.edit.base_content === undefined ? content(item.edit) : undefined;
  return {key, payload, base: text && text.length >= 8192 ? text : undefined};
}

function restore(key: string, payload: string): [string, Pending, Stored] {
  const [id, initial]: [string, Pending] = JSON.parse(payload);
  const record = checkpoint(key, payload, initial);
  const delta = localStorage.getItem(deltaKey(key));
  if (!delta || record.base === undefined) return [id, initial, record];
  const [nextId, next, patch]: [string, Pending, ReturnType<typeof textDiff>] = JSON.parse(delta);
  const kind = next.edit?.kind;
  if (!kind || !("Text" in kind || "Code" in kind)) throw new Error("Missing draft document");
  const text = patch
    ? record.base.slice(0, patch.from) + patch.insert + record.base.slice(patch.to)
    : record.base;
  ("Text" in kind ? kind.Text : kind.Code).lines = linesFromText(text);
  return [nextId, next, {...record, delta}];
}

function unchanged(record: Stored) {
  return localStorage.getItem(record.key) === record.payload &&
    (localStorage.getItem(deltaKey(record.key)) ?? undefined) === record.delta;
}

function forget(record: Stored) {
  if (!unchanged(record)) return;
  localStorage.removeItem(record.key);
  if (record.delta) localStorage.removeItem(deltaKey(record.key));
}

function storeDraft(prefix: string, id: string, item: Pending, old?: Stored): Stored {
  const owned = old && unchanged(old) ? old : undefined;
  if (owned?.base && item.edit) {
    const text = content(item.edit);
    if (text !== undefined) {
      const patch = textDiff(owned.base, text);
      if (!patch || patch.insert.length < text.length / 2) {
        const delta = JSON.stringify([id, item, patch], (k, value) => k === "lines" ? [] : value);
        if (owned.delta === delta) return owned;
        localStorage.setItem(deltaKey(owned.key), delta);
        // A second tab may have completed replay while we were editing.
        if (localStorage.getItem(owned.key) === owned.payload) return {...owned, delta};
      }
    }
  }
  const payload = JSON.stringify([id, item]);
  if (owned && !owned.delta && owned.payload === payload) return owned;
  // Roll over only after the replacement is durable. A quota error leaves
  // both the old checkpoint and its last successful delta recoverable.
  const key = owned && !owned.base ? owned.key : prefix + generateUuid();
  localStorage.setItem(key, payload);
  if (owned && owned.key !== key) forget(owned);
  return checkpoint(key, payload, item);
}

function geometry(w: CanvasWidget): Layout {
  return {id: w.id, x: Math.round(w.x), y: Math.round(w.y),
    width: Math.round(w.width), height: Math.round(w.height), z_index: w.zIndex};
}

function draft(edit: Edit): RustWidget {
  return {...edit, z_index: edit.z_index ?? 1, updated_ts: 0, updated_by: ""};
}

function detached(edit: Edit, id = generateUuid()): Edit {
  const kind = structuredClone(edit.kind);
  const file = "Text" in kind ? kind.Text : "Code" in kind ? kind.Code : null;
  if (file) {
    file.title += " (recovered)";
    file.file_path = null;
  }
  return {...edit, id, kind, base: undefined, base_content: undefined, x: edit.x + 48, y: edit.y + 48};
}

/** Each room has its own outbox. Preserve pending payloads until their requests
 * succeed. A single writer per widget prevents out-of-order saves and deletes. */
export class RoomQueue {
  private readonly queued = new Map<string, Pending>();
  private readonly sending = new Map<string, Promise<boolean>>();
  private readonly timers = new Map<string, number>();
  private readonly since = new Map<string, number>();
  // Only ordered SSE events advance the patch baseline. An HTTP response
  // can arrive before its echo, or after several more remote edits.
  private readonly stream = new Map<string, VersionedKind>();
  private readonly confirmed = new Map<string, VersionedKind>();
  private readonly inFlight = new Map<string, Edit>();
  private readonly moving = new Map<string, Layout>();
  private readonly echoed = new WeakSet<Edit | Layout>();
  private readonly stored = new Map<string, Stored>();
  private readonly restored = new WeakSet<Edit>();
  private active = true;
  private storageFailed = false;
  private readonly key: string;
  private readonly onPending: (count: number) => void;
  private readonly warn: (message: string) => void;
  private readonly onConflict: (recovered: RustWidget) => void;

  constructor(
    key: string | null,
    onPending: (count: number) => void,
    warn: (message: string) => void,
    onConflict: (recovered: RustWidget) => void,
  ) {
    this.key = key === null ? "" : key + ".item.";
    this.onPending = onPending;
    this.warn = warn;
    this.onConflict = onConflict;
    if (key === null) return;
    try {
      // Read the legacy room array as well as independent per-draft entries.
      const legacy = localStorage.getItem(key);
      const items: [string, Pending, Stored?][] = JSON.parse(legacy ?? "[]");
      for (let i = 0; i < localStorage.length; i++) {
        const slot = localStorage.key(i);
        if (!slot?.startsWith(this.key)) continue;
        const entry = localStorage.getItem(slot);
        if (entry) items.push(restore(slot, entry));
      }
      const edits = new Set<string>();
      const collisions = new Set<string>();
      for (const [id, item] of items) {
        if (item.remove) collisions.add(id);
        if (!item.edit) continue;
        if (edits.has(id)) collisions.add(id);
        edits.add(id);
      }
      const redundant: Stored[] = [];
      for (let [id, item, record] of items) {
        if (item.edit && collisions.has(id)) {
          // No tab is entitled to overwrite the original on restore. The
          // storage UUID keeps copies stable across simultaneous reloads.
          const copy = detached(item.edit, record?.key.slice(this.key.length));
          id = copy.id;
          item = {edit: copy};
        }
        if (item.edit) this.restored.add(item.edit);
        const previous = this.queued.get(id);
        if (previous) {
          if (record) redundant.push(record);
          this.queued.set(id, previous.remove || item.remove ? {remove: true} : {...previous, ...item});
        } else {
          this.queued.set(id, item);
          if (record) this.stored.set(id, record);
        }
      }
      if (legacy || collisions.size || redundant.length) {
        this.persist();
        if (!this.storageFailed) {
          if (legacy && localStorage.getItem(key) === legacy) localStorage.removeItem(key);
          for (const entry of redundant) forget(entry);
        }
      }
    } catch {
      this.warn("Cannot read offline drafts in this browser.");
    }
    this.onPending(this.queued.size);
  }

  private persist(...changed: string[]) {
    if (!this.key) return;
    try {
      // Only migration and recovery from a failed write need a full scan.
      // A drag must not serialize unrelated large documents or pending images.
      const ids = changed.length && !this.storageFailed
        ? changed : new Set([...this.queued.keys(), ...this.stored.keys()]);
      // Each draft owns a key. A read/modify/write of one shared room array
      // loses updates when two tabs persist different drafts simultaneously.
      for (const id of ids) {
        const item = this.queued.get(id);
        if (!item) continue;
        this.stored.set(id, storeDraft(this.key, id, item, this.stored.get(id)));
      }
      // Persist recovered copies before deleting the previous records.
      for (const id of ids) {
        const entry = this.stored.get(id);
        if (!entry || this.queued.has(id)) continue;
        forget(entry);
        this.stored.delete(id);
      }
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

  private observe(id: string, remote: VersionedKind) {
    this.stream.set(id, remote);
    const latest = this.confirmed.get(id);
    if (latest && newer(latest, remote)) return latest.kind;
    this.confirmed.set(id, remote);
    const sent = this.inFlight.get(id);
    if (sent && content(sent) !== undefined && !documentChange(sent.kind, remote.kind)) {
      this.echoed.add(sent);
    }
    return remote.kind;
  }

  private visible(id: string, remote: VersionedKind) {
    const pending = this.queued.get(id);
    let kind = this.observe(id, remote);
    if (pending?.remove) return null;
    if (pending?.edit && !this.echoed.has(pending.edit)) kind = pending.edit.kind;
    return pending?.pin ? withPin(kind, pending.pin) : kind;
  }

  incoming(remote: RustWidget): RustWidget | null {
    const kind = this.visible(remote.id, remote);
    return kind && {...remote, kind, ...this.layoutOverlay(remote)};
  }

  /** undefined signals a missing baseline and requires a new snapshot. */
  patch({id, base, revision, change}: WidgetPatch) {
    const prior = this.stream.get(id);
    if (!prior || !sameRevision(prior, base)) return undefined;
    const kind = applyWidgetChange(prior.kind, change);
    return kind && this.visible(id, {...revision, kind});
  }

  snapshot(rows: RustWidget[]) {
    this.stream.clear();
    this.confirmed.clear();
    const merged = new Map<string, RustWidget>();
    for (const remote of rows) {
      const item = this.incoming(remote);
      if (item) merged.set(item.id, item);
    }
    for (const [id, pending] of this.queued) {
      if (pending.edit && !merged.has(id)) {
        const w = draft(pending.edit);
        if (pending.pin) w.kind = withPin(w.kind, pending.pin);
        merged.set(id, {...w, ...pending.layout});
      }
      if (!pending.edit && !this.sending.has(id) && !this.stream.has(id)) {
        this.queued.delete(id);
        this.persist(id);
      }
    }
    return [...merged.values()];
  }

  /** A move echoed on the ordered stream is complete even when the HTTP
   * response is still on the way. Shield only a newer drag from its echo. */
  layoutOverlay(remote: Layout) {
    const sent = this.moving.get(remote.id);
    if (sent && sent.x === remote.x && sent.y === remote.y && sent.width === remote.width &&
        sent.height === remote.height && sent.z_index === remote.z_index) this.echoed.add(sent);
    const pending = this.queued.get(remote.id)?.layout;
    return pending && !this.echoed.has(pending) ? pending : undefined;
  }

  edit(w: CanvasWidget) {
    const item = this.queued.get(w.id) ?? {};
    if (item.remove) return;
    // Another live tab can still own a draft we just loaded. Start a new
    // storage entry if the user edits it before the replay is acknowledged.
    if (item.edit && this.restored.has(item.edit)) this.stored.delete(w.id);
    const prior = this.confirmed.get(w.id);
    const base = item.edit ? item.edit.base : prior && revisionOf(prior);
    const base_content = item.edit ? item.edit.base_content : !base && prior ? content(prior) : undefined;
    item.edit = {...geometry(w), kind: canvasWidgetToRustKind(w), base, base_content};
    this.queued.set(w.id, item);
    this.persist(w.id);
    this.schedule(w.id, 150);
  }

  pin(id: string, pin: RustImagePin) {
    const item = this.queued.get(id) ?? {};
    if (item.remove) return;
    item.pin = pin;
    this.queued.set(id, item);
    this.persist(id);
    this.schedule(id, 80);
  }

  move(w: CanvasWidget) {
    const item = this.queued.get(w.id) ?? {};
    if (item.remove) return;
    item.layout = geometry(w);
    this.queued.set(w.id, item);
    this.persist(w.id);
    this.schedule(w.id, 80);
  }

  remove(id: string) {
    const edit = this.queued.get(id)?.edit;
    if (edit && this.restored.has(edit)) this.stored.delete(id);
    this.queued.set(id, {remove: true});
    this.persist(id);
    this.schedule(id, 0);
  }

  deleted(id: string) {
    const item = this.queued.get(id);
    if (item?.edit) this.recover(id, item.edit);
    this.queued.delete(id);
    this.stream.delete(id);
    this.confirmed.delete(id);
    this.persist(id);
  }

  private recover(id: string, edit: Edit) {
    const copy = detached(edit);
    this.queued.delete(id);
    this.queued.set(copy.id, {edit: copy});
    this.persist(copy.id, id);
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

  private async write(edit: Edit, conflict: () => void): Promise<VersionedKind | null> {
    const {id, base, kind} = edit;
    // New widgets and drafts persisted by older clients use the original API.
    if (!base) {
      // A create may have succeeded before a lost response. Never let its
      // retry overwrite subsequent edits to that UUID.
      return upsertRustWidget(edit.base_content === undefined ? {...edit, create_only: true} : edit, conflict);
    }
    const prior = this.confirmed.get(id);
    if (prior) {
      const change = documentChange(prior.kind, kind);
      if (!change) return prior; // includes a retry after a lost acknowledgment
      if (sameRevision(prior, base)) {
        const revision = await patchRustWidget(id, base, change, conflict);
        return revision && {...revision, kind};
      }
    }
    conflict();
    return null;
  }

  private async drain(id: string) {
    while (this.active) {
      const item = this.queued.get(id);
      if (!item) return true;
      const {edit, pin, layout, remove} = item;
      if (remove) {
        if (!await deleteRustWidget(id)) return false;
        this.confirmed.delete(id);
      } else if (edit) {
        let conflict = false;
        this.inFlight.set(id, edit);
        const saved = await this.write(edit, () => { conflict = true; });
        this.inFlight.delete(id);
        if (item !== this.queued.get(id)) continue;
        if (!saved) {
          if (conflict && item.edit) this.recover(id, item.edit);
          return false;
        }
        const current = this.confirmed.get(id);
        if (!current || !newer(current, saved)) this.confirmed.set(id, saved);
        if (item.edit === edit) delete item.edit;
        else if (item.edit) {
          item.edit.base = revisionOf(saved);
          item.edit.base_content = item.edit.base ? undefined : content(saved);
        }
      } else if (pin) {
        let closed = false;
        const saved = await patchRustWidget(id, undefined, {op: "pin", pin}, () => { closed = true; });
        if (!saved && !closed) return false;
        if (item.pin === pin) delete item.pin;
      } else if (layout) {
        this.moving.set(id, layout);
        const moved = await moveResizeRustWidget(layout);
        this.moving.delete(id);
        if (!moved && !this.echoed.has(layout)) return false;
        if (item.layout === layout) delete item.layout;
      }
      if (item === this.queued.get(id) && !item.edit && !item.pin && !item.layout) this.queued.delete(id);
      this.persist(id);
    }
    return false;
  }

  async flush() {
    const results = await Promise.all([...this.queued.keys()].map(id => this.send(id)));
    return results.every(Boolean) && !this.hasPending;
  }
}
