import { useEffect, useRef } from "react";
import type {
  RustCanvasPixel,
  RustRgbColor,
  RustStrokePoint,
  RustVectorStroke,
} from "../lib/bridge";
import type { CameraState } from "../types/workspace";

/** World pixels per TUI half-block pixel cell (matches `tcanvas-core::VECTOR_TO_TUI_PIXEL_SCALE`). */
export const PIXEL_WORLD_SIZE = 4;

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

export function pixelKey(x: number, y: number): string {
  return `${x},${y}`;
}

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
  drawRef: React.MutableRefObject<() => void>;
}

export function CanvasDrawingLayer({
  pixelsRef,
  strokesRef,
  activeStrokeRef,
  cameraRef,
  drawRef,
}: CanvasDrawingLayerProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const draw = () => {
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      const width = window.innerWidth;
      const height = window.innerHeight;
      const targetW = Math.round(width * dpr);
      const targetH = Math.round(height * dpr);
      if (canvas.width !== targetW || canvas.height !== targetH) {
        canvas.width = targetW;
        canvas.height = targetH;
      }
      render(
        canvas,
        pixelsRef.current,
        strokesRef.current,
        activeStrokeRef.current,
        cameraRef.current,
        width,
        height,
        dpr
      );
    };

    drawRef.current = draw;
    draw();

    window.addEventListener("resize", draw, { passive: true });
    return () => {
      window.removeEventListener("resize", draw);
      drawRef.current = () => {};
    };
  }, [pixelsRef, strokesRef, activeStrokeRef, cameraRef, drawRef]);

  return (
    <canvas
      ref={canvasRef}
      aria-hidden="true"
      className="pointer-events-none fixed inset-0 z-0 h-full w-full"
    />
  );
}

function drawSmoothStroke(
  ctx: CanvasRenderingContext2D,
  stroke: RustVectorStroke,
  cam: CameraState,
  viewW: number,
  viewH: number
) {
  const pts = stroke.points;
  if (pts.length === 0) return;

  const lineWidth = Math.max(1, (stroke.width10 / 10) * cam.zoom);
  const pad = lineWidth + 8;

  // Quick viewport bounding-box cull
  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  for (let i = 0; i < pts.length; i++) {
    const sx = (pts[i].x10 / 10) * cam.zoom + cam.x;
    const sy = (pts[i].y10 / 10) * cam.zoom + cam.y;
    if (sx < minX) minX = sx;
    if (sy < minY) minY = sy;
    if (sx > maxX) maxX = sx;
    if (sy > maxY) maxY = sy;
  }
  if (maxX < -pad || minX > viewW + pad || maxY < -pad || minY > viewH + pad) {
    return;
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
  pixels: Map<string, RustCanvasPixel>,
  strokes: Map<string, RustVectorStroke>,
  activeStroke: RustVectorStroke | null,
  cam: CameraState,
  width: number,
  height: number,
  dpr: number
) {
  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, width, height);

  // 1. Render TUI-originated sparse pixels underneath vector strokes
  if (pixels.size > 0) {
    const cellScreen = PIXEL_WORLD_SIZE * cam.zoom;
    const drawSize = Math.max(1.25, cellScreen + 0.45);
    const minPx = Math.floor(-cam.x / cellScreen) - 1;
    const maxPx = Math.ceil((width - cam.x) / cellScreen) + 1;
    const minPy = Math.floor(-cam.y / cellScreen) - 1;
    const maxPy = Math.ceil((height - cam.y) / cellScreen) + 1;

    let lastStyle = "";
    for (const pixel of pixels.values()) {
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
  for (const stroke of strokes.values()) {
    drawSmoothStroke(ctx, stroke, cam, width, height);
  }
  if (activeStroke) {
    drawSmoothStroke(ctx, activeStroke, cam, width, height);
  }
}
