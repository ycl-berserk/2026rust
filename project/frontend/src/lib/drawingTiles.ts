import type { RustCanvasPixel, RustVectorStroke } from "./bridge";
import type { CameraState } from "../types/workspace";

/** World units per TUI half-block (matches tcanvas-core). */
export const PIXEL_WORLD_SIZE = 4;
export function pixelKey(x: number, y: number) { return `${x},${y}`; }

export type DrawingChange = { pixels?: readonly RustCanvasPixel[]; strokeIds?: readonly string[] };
type DrawingItem = RustCanvasPixel | RustVectorStroke;
type Entry = { item: DrawingItem; order: number };
type Tile = { x: number; y: number; entries: Set<Entry> };
type Range = { x: number; y: number; w: number; h: number };
type Scene = { pixels: RustCanvasPixel[]; strokes: RustVectorStroke[] };
const SIZE = 64;
// At 20% zoom cover minimum stroke width, pixel overdraw and the rounding
// of clip edges to integral backing-store pixels, including at 0.5 DPR.
const MARGIN = 12;
const bounds = new WeakMap<RustVectorStroke, { left: number; top: number; right: number; bottom: number }>();

/** Only completed strokes are immutable. Never cache a live preview here. */
export function strokeBounds(stroke: RustVectorStroke) {
  const cached = bounds.get(stroke);
  if (cached) return cached;
  let left = Infinity, top = Infinity, right = -Infinity, bottom = -Infinity;
  for (const {x10, y10} of stroke.points) {
    left = Math.min(left, x10);
    top = Math.min(top, y10);
    right = Math.max(right, x10);
    bottom = Math.max(bottom, y10);
  }
  const r = stroke.width10 / 20;
  const box = { left: left / 10 - r, top: top / 10 - r, right: right / 10 + r, bottom: bottom / 10 + r };
  bounds.set(stroke, box);
  return box;
}

function tileRange(item: DrawingItem) {
  const {left, top, right, bottom} = "points" in item ? strokeBounds(item) : {
    left: item.x * PIXEL_WORLD_SIZE, top: item.y * PIXEL_WORLD_SIZE,
    right: (item.x + 1) * PIXEL_WORLD_SIZE, bottom: (item.y + 1) * PIXEL_WORLD_SIZE,
  };
  const x = Math.floor((left - MARGIN) / SIZE), y = Math.floor((top - MARGIN) / SIZE);
  const w = Math.floor((right + MARGIN) / SIZE) - x + 1;
  const h = Math.floor((bottom + MARGIN) / SIZE) - y + 1;
  // A stroke spanning a huge world must not allocate an unbounded grid.
  return w * h <= 256 && w > 0 && h > 0 ? {x, y, w, h} : null;
}

function unchanged(a: DrawingItem, b: DrawingItem) {
  if (a.color?.r !== b.color?.r || a.color?.g !== b.color?.g || a.color?.b !== b.color?.b) return false;
  if (!("points" in a)) return !("points" in b);
  return "points" in b && a.width10 === b.width10 && a.points.length === b.points.length &&
    a.points.every((p,i) => p.x10 === b.points[i].x10 && p.y10 === b.points[i].y10);
}

/** Match tcanvas-core's deterministic stacking order regardless of SSE arrival. */
export function strokeOrder(a: RustVectorStroke, b: RustVectorStroke) {
  if (a.updated_ts !== b.updated_ts) return a.updated_ts - b.updated_ts;
  if (a.updated_by !== b.updated_by) return a.updated_by < b.updated_by ? -1 : 1;
  return a.id < b.id ? -1 : a.id > b.id ? 1 : 0;
}

function scene(entries: Set<Entry>): Scene {
  const pixels: RustCanvasPixel[] = [];
  const strokes: RustVectorStroke[] = [];
  // Pixel edges can overlap slightly, so retain their original map order.
  for (const {item} of [...entries].sort((a,b) => a.order - b.order)) {
    if ("points" in item) strokes.push(item);
    else pixels.push(item);
  }
  return { pixels, strokes: strokes.sort(strokeOrder) };
}

/** World-space buckets survive camera motion and coalesce overlapping edits. */
export class DrawingTiles {
  private entries = new Map<string, Entry>();
  private tiles = new Map<string, Tile>();
  private large = new Set<Entry>();
  private dirty = new Set<Tile>();
  private order = 0;
  private invalid = false;
  private view?: Range & { scene: Scene };

  reset(pixels: Map<string, RustCanvasPixel>, strokes: Map<string, RustVectorStroke>) {
    this.view = undefined;
    this.entries.clear();
    this.tiles.clear();
    this.large.clear();
    this.order = 0;
    for (const [key, item] of pixels) this.replace(key, item);
    for (const [id, item] of strokes) this.replace(id, item);
    this.clearDamage();
  }

  private candidates({x, y, w, h}: Range) {
    const found = new Set(this.large);
    const collect = (tile?: Tile) => {
      if (tile) for (const entry of tile.entries) found.add(entry);
    };
    if (w * h > this.tiles.size) {
      // A zoomed-out sparse board may have more empty tiles than occupied ones.
      for (const t of this.tiles.values()) {
        if (t.x >= x && t.x < x + w && t.y >= y && t.y < y + h) collect(t);
      }
    } else {
      for (let i = 0; i < w; i++) {
        for (let j = 0; j < h; j++) collect(this.tiles.get(pixelKey(x + i, y + j)));
      }
    }
    return found;
  }

  /** Input dimensions are CSS pixels. Only refresh candidates at tile edges. */
  viewport(cam: CameraState, width: number, height: number) {
    if (this.entries.size < 128 || cam.zoom < 0.2) return null;
    const size = cam.zoom * SIZE;
    const x = Math.floor(-cam.x / size), y = Math.floor(-cam.y / size);
    const w = Math.ceil((width - cam.x) / size) - x;
    const h = Math.ceil((height - cam.y) / size) - y;
    const old = this.view;
    if (old && old.x === x && old.y === y && old.w === w && old.h === h) return old.scene;
    const range = {x, y, w, h};
    this.view = {...range, scene: scene(this.candidates(range))};
    return this.view.scene;
  }

  private reordered(a: DrawingItem, b: DrawingItem) {
    if (!("points" in a) || !("points" in b) || !strokeOrder(a, b)) return false;
    const range = tileRange(a);
    if (!range) return true;
    for (const {item} of this.candidates(range)) {
      if ("points" in item && item.id !== a.id &&
          (strokeOrder(a, item) < 0) !== (strokeOrder(b, item) < 0)) return true;
    }
    return false;
  }

  private index(entry: Entry, add: boolean) {
    const range = tileRange(entry.item);
    if (!range) {
      if (add) this.large.add(entry);
      else this.large.delete(entry);
      this.invalid = true;
      return;
    }
    for (let i = 0; i < range.w; i++) {
      for (let j = 0; j < range.h; j++) {
        const x = range.x + i, y = range.y + j;
        const key = pixelKey(x, y);
        const tile = this.tiles.get(key) ?? {x, y, entries: new Set<Entry>()};
        if (add) tile.entries.add(entry);
        else tile.entries.delete(entry);
        this.tiles.set(key, tile);
        this.dirty.add(tile);
      }
    }
  }

  private replace(key: string, item?: DrawingItem) {
    const old = this.entries.get(key);
    if (old?.item === item) return;
    this.view = undefined;
    // A server acknowledgement can move optimistic ink below a peer's stroke.
    if (old && item && unchanged(old.item, item) && !this.reordered(old.item, item)) {
      old.item = item;
      return;
    }
    if (old) this.index(old, false);
    if (item) {
      const entry = { item, order: old?.order ?? ++this.order };
      this.entries.set(key, entry);
      this.index(entry, true);
    } else this.entries.delete(key);
  }

  update(change: DrawingChange, strokes: Map<string, RustVectorStroke>) {
    for (const p of change.pixels ?? []) this.replace(pixelKey(p.x, p.y), p.color ? p : undefined);
    for (const id of change.strokeIds ?? []) this.replace(id, strokes.get(id));
  }

  clearDamage() {
    for (const t of this.dirty) if (!t.entries.size) this.tiles.delete(pixelKey(t.x, t.y));
    this.dirty.clear();
    this.invalid = false;
  }

  get hasDamage() { return this.invalid || this.dirty.size > 0; }

  /** Null requests a full repaint. Empty rectangles mean the edit is offscreen. */
  consume(cam: CameraState, width: number, height: number, dpr: number) {
    if (this.invalid || cam.zoom < 0.2 || dpr < 0.5) {
      this.clearDamage();
      return null;
    }
    const rects: [number, number, number, number][] = [];
    const visible = new Set<Entry>();
    const edge = (tile: number, offset: number) => Math.round((tile * SIZE * cam.zoom + offset) * dpr);
    for (const t of this.dirty) {
      const left = Math.max(0, edge(t.x, cam.x)), top = Math.max(0, edge(t.y, cam.y));
      const right = Math.min(width, edge(t.x + 1, cam.x)), bottom = Math.min(height, edge(t.y + 1, cam.y));
      if (right <= left || bottom <= top) continue;
      rects.push([left, top, right - left, bottom - top]);
      for (const entry of t.entries) visible.add(entry);
    }
    this.clearDamage();
    if (rects.length) for (const entry of this.large) visible.add(entry);
    return { rects, ...scene(visible) };
  }
}
