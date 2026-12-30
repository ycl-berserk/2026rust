import { useEffect, useRef } from "react";
import type {
  RustCanvasPixel,
  RustRgbColor,
  RustStrokePoint,
  RustVectorStroke,
} from "../lib/bridge";
import type { CameraState } from "../types/workspace";
import { DrawingTiles, PIXEL_WORLD_SIZE, pixelKey, strokeBounds, strokeOrder, type DrawingChange } from "../lib/drawingTiles";

export { PIXEL_WORLD_SIZE, pixelKey };
export type DrawCanvas = (change?: "preview" | DrawingChange) => void;

export interface BrushPresetColor {
  name: string;
  hex: string;
}

export const BRUSH_PRESET_COLORS: BrushPresetColor[] = [
  { name: "Ink", hex: "#1e293b" },
  { name: "White", hex: "#f0f0f5" },
  { name: "Red", hex: "#eb5757" },
  { name: "Amber", hex: "#f2c94c" },
  { name: "Emerald", hex: "#48c78e" },
  { name: "Cyan", hex: "#4ec9b0" },
  { name: "Blue", hex: "#569cd6" },
  { name: "Violet", hex: "#c586c0" },
];

export const BRUSH_SIZE_PRESETS = [
  { id: 0, label: "S", width10: 25, dotPx: 4 },
  { id: 1, label: "M", width10: 50, dotPx: 7 },
  { id: 2, label: "L", width10: 95, dotPx: 10 },
  { id: 3, label: "XL", width10: 165, dotPx: 14 },
] as const;

export function hexToRgb(hex: string): RustRgbColor {
  const clean = hex.replace(/^#/, "");
  if (clean.length !== 6) return { r: 86, g: 156, b: 214 };
  const r = Number.parseInt(clean.slice(0, 2), 16);
  const g = Number.parseInt(clean.slice(2, 4), 16);
  const b = Number.parseInt(clean.slice(4, 6), 16);
  return {
    r: Number.isFinite(r) ? r : 86,
    g: Number.isFinite(g) ? g : 156,
    b: Number.isFinite(b) ? b : 214,
  };
}

export function worldToStrokePoint(worldX: number, worldY: number): RustStrokePoint {
  return {
    x10: Math.round(worldX * 10),
    y10: Math.round(worldY * 10),
  };
}

export function worldToPixelCoord(worldX: number, worldY: number): [number, number] {
  return [
    Math.floor(worldX / PIXEL_WORLD_SIZE),
    Math.floor(worldY / PIXEL_WORLD_SIZE),
  ];
}

function pointToSegmentDistSq(
  px: number,
  py: number,
  ax: number,
  ay: number,
  bx: number,
  by: number
): number {
  const abx = bx - ax;
  const aby = by - ay;
  const lenSq = abx * abx + aby * aby;
  if (lenSq < 1e-6) {
    const dx = px - ax;
    const dy = py - ay;
    return dx * dx + dy * dy;
  }
  const t = Math.max(0, Math.min(1, ((px - ax) * abx + (py - ay) * aby) / lenSq));
  const cx = ax + t * abx;
  const cy = ay + t * aby;
  const dx = px - cx;
  const dy = py - cy;
  return dx * dx + dy * dy;
}

/**
 * Find all active vector strokes whose centerline comes within `eraserRadius + strokeWidth / 2`
 * of world point `(worldX, worldY)`.
 */
export function findHitStrokeIds(
  strokes: Map<string, RustVectorStroke>,
  worldX: number,
  worldY: number,
  eraserRadiusWorld: number
): string[] {
  const hits: string[] = [];
  for (const stroke of strokes.values()) {
    const box = strokeBounds(stroke);
    if (worldX < box.left - eraserRadiusWorld || worldX > box.right + eraserRadiusWorld ||
        worldY < box.top - eraserRadiusWorld || worldY > box.bottom + eraserRadiusWorld) continue;
    const pts = stroke.points;
    if (pts.length === 0) continue;
    const threshold = eraserRadiusWorld + stroke.width10 / 20;
    const thresholdSq = threshold * threshold;

    if (pts.length === 1) {
      const dx = worldX - pts[0].x10 / 10;
      const dy = worldY - pts[0].y10 / 10;
      if (dx * dx + dy * dy <= thresholdSq) {
        hits.push(stroke.id);
      }
      continue;
    }

    for (let i = 0; i < pts.length - 1; i++) {
      const distSq = pointToSegmentDistSq(
        worldX,
        worldY,
        pts[i].x10 / 10,
        pts[i].y10 / 10,
        pts[i + 1].x10 / 10,
        pts[i + 1].y10 / 10
      );
      if (distSq <= thresholdSq) {
        hits.push(stroke.id);
        break;
      }
    }
  }
  return hits;
}

/**
 * Collect any TUI-originated sparse pixels within `eraserRadiusWorld` of `(worldX, worldY)`
 * so the Web eraser also cleanly erases TUI pixel drawings.
 */
export function findHitPixels(
  pixels: Map<string, RustCanvasPixel>,
  worldX: number,
  worldY: number,
  eraserRadiusWorld: number
): RustCanvasPixel[] {
  if (pixels.size === 0) return [];
  const [cx, cy] = worldToPixelCoord(worldX, worldY);
  const cellRadius = Math.max(1, Math.ceil(eraserRadiusWorld / PIXEL_WORLD_SIZE));
  const r2 = cellRadius * cellRadius;
  const erased: RustCanvasPixel[] = [];
  for (let dy = -cellRadius; dy <= cellRadius; dy++) {
    for (let dx = -cellRadius; dx <= cellRadius; dx++) {
      if (dx * dx + dy * dy > r2 + 1) continue;
      const px = cx + dx;
      const py = cy + dy;
      if (pixels.has(pixelKey(px, py))) {
        erased.push({ x: px, y: py, color: null });
      }
    }
  }
  return erased;
}

interface CanvasDrawingLayerProps {
  pixelsRef: React.RefObject<Map<string, RustCanvasPixel>>;
  strokesRef: React.RefObject<Map<string, RustVectorStroke>>;
  activeStrokeRef: React.RefObject<RustVectorStroke | null>;
  cameraRef: React.RefObject<CameraState>;
  drawRef: React.MutableRefObject<DrawCanvas>;
}

export function CanvasDrawingLayer({
  pixelsRef,
  strokesRef,
  activeStrokeRef,
  cameraRef,
  drawRef,
}: CanvasDrawingLayerProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const previewRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    const preview = previewRef.current;
    if (!canvas || !preview) return;
    let frame: number | null = null;
    let previewVisible = false;
    let previewDirty = false;
    const tiles = new DrawingTiles();
    let sources: {pixels: typeof pixelsRef.current; strokes: typeof strokesRef.current} | undefined;
    let lastCamera: CameraState | undefined;
    let lastDpr = 0;

    const paint = (full: boolean) => {
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      const width = window.innerWidth;
      const height = window.innerHeight;
      const targetW = Math.round(width * dpr);
      const targetH = Math.round(height * dpr);
      const resized = canvas.width !== targetW || canvas.height !== targetH;
      if (resized) {
        canvas.width = targetW;
        canvas.height = targetH;
      }
      const pixels = pixelsRef.current, strokes = strokesRef.current, cam = cameraRef.current;
      const moved = !lastCamera || lastCamera.x !== cam.x || lastCamera.y !== cam.y ||
        lastCamera.zoom !== cam.zoom || lastDpr !== dpr || resized;
      if (sources?.pixels !== pixels || sources.strokes !== strokes || (full && !pixels.size && !strokes.size)) {
        tiles.reset(pixels, strokes);
        sources = {pixels, strokes};
        full = true;
      }
      if (full || moved || tiles.hasDamage) {
        if (full || moved) tiles.clearDamage();
        const patch = full || moved ? null : tiles.consume(cam, targetW, targetH, dpr);
        if (!patch || patch.rects.length) {
          const scene = patch ?? tiles.viewport(cam, width, height);
          render(canvas, scene?.pixels ?? pixels.values(), scene?.strokes ?? [...strokes.values()].sort(strokeOrder),
            cam, width, height, dpr, patch);
        }
      }
      lastCamera = {...cam};
      lastDpr = dpr;

      const stroke = activeStrokeRef.current;
      if (!previewDirty && !moved && !!stroke === previewVisible) return;
      previewDirty = false;
      if (!stroke && !previewVisible) return;
      if (preview.width !== targetW || preview.height !== targetH) {
        preview.width = targetW;
        preview.height = targetH;
      }
      const ctx = preview.getContext("2d");
      if (!ctx) return;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, width, height);
      if (stroke) drawSmoothStroke(ctx, stroke, cam, width, height, true);
      previewVisible = Boolean(stroke);
    };

    const draw = () => {
      if (frame !== null) cancelAnimationFrame(frame);
      frame = null;
      paint(true);
    };

    // Multiple incoming edits share a clip and repaint overlapping items once.
    drawRef.current = change => {
      if (!change) return draw();
      if (change === "preview") previewDirty = true;
      else tiles.update(change, strokesRef.current);
      frame ??= requestAnimationFrame(() => {
        frame = null;
        paint(false);
      });
    };
    draw();

    window.addEventListener("resize", draw, { passive: true });
    return () => {
      if (frame !== null) cancelAnimationFrame(frame);
      window.removeEventListener("resize", draw);
      drawRef.current = () => {};
    };
  }, [pixelsRef, strokesRef, activeStrokeRef, cameraRef, drawRef]);

  const layerClass = "pointer-events-none fixed inset-0 z-0 h-full w-full";
  return (
    <>
      <canvas ref={canvasRef} aria-hidden="true" className={layerClass} />
      <canvas ref={previewRef} aria-hidden="true" className={layerClass} />
    </>
  );
}

function drawSmoothStroke(
  ctx: CanvasRenderingContext2D,
  stroke: RustVectorStroke,
  cam: CameraState,
  viewW: number,
  viewH: number,
  preview = false
) {
  const pts = stroke.points;
  if (pts.length === 0) return;

  const lineWidth = Math.max(1, (stroke.width10 / 10) * cam.zoom);
  if (!preview) {
    const box = strokeBounds(stroke);
    if (box.right * cam.zoom + cam.x < -1 || box.left * cam.zoom + cam.x > viewW + 1 ||
        box.bottom * cam.zoom + cam.y < -1 || box.top * cam.zoom + cam.y > viewH + 1) return;
  }

  const cssColor = `rgb(${stroke.color.r},${stroke.color.g},${stroke.color.b})`;

  if (pts.length === 1) {
    const sx = (pts[0].x10 / 10) * cam.zoom + cam.x;
    const sy = (pts[0].y10 / 10) * cam.zoom + cam.y;
    ctx.fillStyle = cssColor;
    ctx.beginPath();
    ctx.arc(sx, sy, lineWidth / 2, 0, Math.PI * 2);
    ctx.fill();
    return;
  }

  ctx.strokeStyle = cssColor;
  ctx.lineWidth = lineWidth;
  ctx.lineCap = "round";
  ctx.lineJoin = "round";

  ctx.beginPath();
  const x0 = (pts[0].x10 / 10) * cam.zoom + cam.x;
  const y0 = (pts[0].y10 / 10) * cam.zoom + cam.y;
  ctx.moveTo(x0, y0);

  if (pts.length === 2) {
    const x1 = (pts[1].x10 / 10) * cam.zoom + cam.x;
    const y1 = (pts[1].y10 / 10) * cam.zoom + cam.y;
    ctx.lineTo(x1, y1);
  } else {
    for (let i = 1; i < pts.length - 1; i++) {
      const cx = (pts[i].x10 / 10) * cam.zoom + cam.x;
      const cy = (pts[i].y10 / 10) * cam.zoom + cam.y;
      const nx = (pts[i + 1].x10 / 10) * cam.zoom + cam.x;
      const ny = (pts[i + 1].y10 / 10) * cam.zoom + cam.y;
      ctx.quadraticCurveTo(cx, cy, (cx + nx) / 2, (cy + ny) / 2);
    }
    const last = pts[pts.length - 1];
    ctx.lineTo((last.x10 / 10) * cam.zoom + cam.x, (last.y10 / 10) * cam.zoom + cam.y);
  }
  ctx.stroke();
}

function render(
  canvas: HTMLCanvasElement,
  pixels: Iterable<RustCanvasPixel>,
  strokes: Iterable<RustVectorStroke>,
  cam: CameraState,
  width: number,
  height: number,
  dpr: number,
  patch: ReturnType<DrawingTiles["consume"]>
) {
  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  if (patch) {
    ctx.save();
    ctx.resetTransform();
    ctx.beginPath();
    for (const rect of patch.rects) {
      ctx.clearRect(...rect);
      ctx.rect(...rect);
    }
    ctx.clip();
  } else {
    ctx.resetTransform();
    ctx.clearRect(0, 0, canvas.width, canvas.height);
  }
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

  // 1. Render TUI-originated sparse pixels underneath vector strokes
  {
    const cellScreen = PIXEL_WORLD_SIZE * cam.zoom;
    const drawSize = Math.max(1.25, cellScreen + 0.45);
    const minPx = Math.floor(-cam.x / cellScreen) - 1;
    const maxPx = Math.ceil((width - cam.x) / cellScreen) + 1;
    const minPy = Math.floor(-cam.y / cellScreen) - 1;
    const maxPy = Math.ceil((height - cam.y) / cellScreen) + 1;

    let lastStyle = "";
    for (const pixel of pixels) {
      if (!pixel.color) continue;
      if (
        pixel.x < minPx ||
        pixel.x > maxPx ||
        pixel.y < minPy ||
        pixel.y > maxPy
      ) {
        continue;
      }
      const sx = pixel.x * cellScreen + cam.x;
      const sy = pixel.y * cellScreen + cam.y;
      const style = `rgb(${pixel.color.r},${pixel.color.g},${pixel.color.b})`;
      if (style !== lastStyle) {
        ctx.fillStyle = style;
        lastStyle = style;
      }
      ctx.fillRect(sx, sy, drawSize, drawSize);
    }
  }

  // 2. Render HD anti-aliased Bezier vector strokes
  for (const stroke of strokes) {
    drawSmoothStroke(ctx, stroke, cam, width, height);
  }
  if (patch) ctx.restore();
}
