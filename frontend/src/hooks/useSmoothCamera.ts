import { useCallback, useEffect, useRef, useState } from "react";
import type { CameraState } from "../types/workspace";

export const MIN_ZOOM = 0.2;
export const MAX_ZOOM = 3.0;

interface UseSmoothCameraOptions {
  initial: CameraState;
  worldRef: React.RefObject<HTMLDivElement | null>;
  gridRef: React.RefObject<HTMLDivElement | null>;
  onUserInteract?: () => void;
  onCameraRender?: (camera: CameraState) => void;
}

/**
 * Figma / tldraw-grade smooth infinite canvas camera:
 * - Intercepts Ctrl+Wheel, trackpad pinch, and Ctrl +/-/0 in capture phase ({ passive: false })
 *   so browser page zoom NEVER conflicts or pushes fixed HUD bars out of view.
 * - Uses full floating-point coordinates + rAF exponential damping for 60/120fps silky zoom.
 * - Applies GPU-accelerated translate3d/scale directly to DOM refs during motion for zero stutter.
 */
export function useSmoothCamera({
  initial,
  worldRef,
  gridRef,
  onUserInteract,
  onCameraRender,
}: UseSmoothCameraOptions) {
  const [camera, setCamera] = useState<CameraState>(initial);

  const currentRef = useRef<CameraState>({ ...initial });
  const targetRef = useRef<CameraState>({ ...initial });
  const speedRef = useRef<number>(24);
  const rafRef = useRef<number | null>(null);
  const lastTsRef = useRef<number>(0);
  const lastStatePushRef = useRef<number>(0);
  const onUserInteractRef = useRef(onUserInteract);
  onUserInteractRef.current = onUserInteract;
  const onCameraRenderRef = useRef(onCameraRender);
  onCameraRenderRef.current = onCameraRender;

  const applyDomTransform = useCallback((c: CameraState) => {
    if (worldRef.current) {
      worldRef.current.style.transform = `translate3d(${c.x}px, ${c.y}px, 0) scale(${c.zoom})`;
    }
    if (gridRef.current) {
      // Adaptive dot grid spacing stays visually crisp from 20% to 300% zoom
      let step = 24 * c.zoom;
      while (step < 14) step *= 2;
      while (step > 48) step /= 2;
      const offsetX = ((c.x % step) + step) % step;
      const offsetY = ((c.y % step) + step) % step;
      gridRef.current.style.backgroundSize = `${step}px ${step}px`;
      gridRef.current.style.backgroundPosition = `${offsetX}px ${offsetY}px`;
    }
    onCameraRenderRef.current?.(c);
  }, [worldRef, gridRef]);

  const tick = useCallback(
    (now: number) => {
      const dt = lastTsRef.current
        ? Math.min(0.05, (now - lastTsRef.current) / 1000)
        : 1 / 60;
      lastTsRef.current = now;

      const cur = currentRef.current;
      const tgt = targetRef.current;
      const alpha = 1 - Math.exp(-speedRef.current * dt);

      const nextZoom = cur.zoom + (tgt.zoom - cur.zoom) * alpha;
      const nextX = cur.x + (tgt.x - cur.x) * alpha;
      const nextY = cur.y + (tgt.y - cur.y) * alpha;

      const settled =
        Math.abs(tgt.zoom - nextZoom) < 0.0004 &&
        Math.abs(tgt.x - nextX) < 0.15 &&
        Math.abs(tgt.y - nextY) < 0.15;

      if (settled) {
        currentRef.current = { ...tgt };
        applyDomTransform(currentRef.current);
        setCamera({ ...currentRef.current });
        rafRef.current = null;
        lastTsRef.current = 0;
        return;
      }

      currentRef.current = { x: nextX, y: nextY, zoom: nextZoom };
      applyDomTransform(currentRef.current);

      // Sync React HUD state (~30fps during flight, exact on settle) to avoid render jitter
      if (now - lastStatePushRef.current > 32) {
        lastStatePushRef.current = now;
        setCamera({ ...currentRef.current });
      }

      rafRef.current = window.requestAnimationFrame(tick);
    },
    [applyDomTransform]
  );

  const ensureLoop = useCallback(() => {
    if (rafRef.current === null) {
      lastTsRef.current = 0;
      rafRef.current = window.requestAnimationFrame(tick);
    }
  }, [tick]);

  /** Apply initial DOM transform once mounted */
  useEffect(() => {
    applyDomTransform(currentRef.current);
    return () => {
      if (rafRef.current !== null) {
        window.cancelAnimationFrame(rafRef.current);
      }
    };
  }, [applyDomTransform]);

  /** Smoothly animate camera to a target state (used for Follow, Edge Jump, Fit All) */
  const animateTo = useCallback(
    (next: CameraState, speed = 13) => {
      targetRef.current = {
        x: next.x,
        y: next.y,
        zoom: Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, next.zoom)),
      };
      speedRef.current = speed;
      ensureLoop();
    },
    [ensureLoop]
  );

  /** Immediate zero-lag pan update during pointer drag */
  const setImmediate = useCallback(
    (next: CameraState) => {
      const clamped = {
        x: next.x,
        y: next.y,
        zoom: Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, next.zoom)),
      };
      currentRef.current = clamped;
      targetRef.current = clamped;
      applyDomTransform(clamped);
      setCamera(clamped);
    },
    [applyDomTransform]
  );

  /** Zoom smoothly anchored around screen point (anchorX, anchorY) */
  const zoomAtPoint = useCallback(
    (factor: number, anchorX: number, anchorY: number, speed = 26) => {
      const tgt = targetRef.current;
      const nextZoom = Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, tgt.zoom * factor));
      if (Math.abs(nextZoom - tgt.zoom) < 1e-5) return;

      const worldX = (anchorX - tgt.x) / tgt.zoom;
      const worldY = (anchorY - tgt.y) / tgt.zoom;

      targetRef.current = {
        zoom: nextZoom,
        x: anchorX - worldX * nextZoom,
        y: anchorY - worldY * nextZoom,
      };
      speedRef.current = speed;
      ensureLoop();
    },
    [ensureLoop]
  );

  /**
   * Native non-passive capture listeners on `window`:
   * 1. Ctrl+Wheel / Trackpad Pinch ALWAYS zooms ONLY our canvas — NEVER browser page zoom.
   * 2. Plain Wheel on empty canvas zooms smoothly; plain Wheel inside a scrollable widget scrolls that widget.
   * 3. Ctrl/Cmd + (+/-/0) zooms/resets ONLY our canvas — NEVER browser page zoom.
   */
  useEffect(() => {
    const onWheel = (e: WheelEvent) => {
      const targetEl = e.target as HTMLElement | null;

      // Normalize deltaY across pixel / line / page modes
      let dy = e.deltaY;
      if (e.deltaMode === 1) dy *= 24;
      else if (e.deltaMode === 2) dy *= 320;

      // Case 1: Pinch-to-zoom or Ctrl/Cmd + Wheel ANYWHERE -> always canvas zoom, block browser zoom!
      if (e.ctrlKey || e.metaKey) {
        e.preventDefault();
        e.stopPropagation();
        onUserInteractRef.current?.();
        const clampedDy = Math.max(-180, Math.min(180, dy));
        const sensitivity = 0.0085;
        const factor = Math.exp(-clampedDy * sensitivity);
        zoomAtPoint(factor, e.clientX, e.clientY, 28);
        return;
      }

      // If inside a modal/popover or scrollable widget body, let native inner scroll work naturally
      if (targetEl?.closest("[data-allow-native-scroll='true']")) {
        return;
      }

      // Case 2: Plain wheel on empty canvas (or non-scrollable HUD/window header) -> smooth canvas zoom
      if (targetEl?.closest("[data-canvas-viewport='true']")) {
        e.preventDefault();
        onUserInteractRef.current?.();

        // Shift+Wheel or horizontal trackpad swipe pans horizontally/vertically
        if (e.shiftKey || (Math.abs(e.deltaX) > Math.abs(e.deltaY) && Math.abs(e.deltaX) > 2)) {
          const dx = e.shiftKey && e.deltaX === 0 ? dy : e.deltaX;
          const panDy = e.shiftKey ? 0 : dy;
          const tgt = targetRef.current;
          targetRef.current = {
            ...tgt,
            x: tgt.x - dx,
            y: tgt.y - panDy,
          };
          speedRef.current = 26;
          ensureLoop();
          return;
        }

        const clampedDy = Math.max(-160, Math.min(160, dy));
        const sensitivity = 0.0022;
        const factor = Math.exp(-clampedDy * sensitivity);
        zoomAtPoint(factor, e.clientX, e.clientY, 24);
      }
    };

    // Prevent Safari / WebKit trackpad gesture zoom
    const preventGesture = (e: Event) => {
      e.preventDefault();
    };

    // Intercept Ctrl/Cmd + '+', '-', '=' so browser page zoom never triggers
    const onKeyDown = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey)) return;
      if (
        e.key === "=" ||
        e.key === "+" ||
        e.code === "Equal" ||
        e.code === "NumpadAdd"
      ) {
        e.preventDefault();
        e.stopPropagation();
        onUserInteractRef.current?.();
        zoomAtPoint(1.18, window.innerWidth / 2, window.innerHeight / 2, 16);
      } else if (
        e.key === "-" ||
        e.key === "_" ||
        e.code === "Minus" ||
        e.code === "NumpadSubtract"
      ) {
        e.preventDefault();
        e.stopPropagation();
        onUserInteractRef.current?.();
        zoomAtPoint(1 / 1.18, window.innerWidth / 2, window.innerHeight / 2, 16);
      } else if (e.key === "0" || e.code === "Digit0" || e.code === "Numpad0") {
        e.preventDefault();
        e.stopPropagation();
        onUserInteractRef.current?.();
        const cur = targetRef.current;
        const cx = window.innerWidth / 2;
        const cy = window.innerHeight / 2;
        const wx = (cx - cur.x) / cur.zoom;
        const wy = (cy - cur.y) / cur.zoom;
        animateTo({ zoom: 1, x: cx - wx, y: cy - wy }, 14);
      }
    };

    window.addEventListener("wheel", onWheel, { passive: false, capture: true });
    window.addEventListener("gesturestart", preventGesture, { passive: false });
    window.addEventListener("gesturechange", preventGesture, { passive: false });
    window.addEventListener("gestureend", preventGesture, { passive: false });
    window.addEventListener("keydown", onKeyDown, { capture: true });

    // Multi-touch two-finger pinch-to-zoom & pan (Huawei HarmonyOS tablets, iPad, Surface, Android)
    const activeTouches = new Map<number, { x: number; y: number }>();
    let lastPinchDist = 0;
    let lastPinchMid = { x: 0, y: 0 };

    const onTouchStart = (e: TouchEvent) => {
      if (e.touches.length === 2) {
        e.preventDefault();
        onUserInteractRef.current?.();
        const a = e.touches[0];
        const b = e.touches[1];
        activeTouches.set(a.identifier, { x: a.clientX, y: a.clientY });
        activeTouches.set(b.identifier, { x: b.clientX, y: b.clientY });
        lastPinchDist = Math.hypot(b.clientX - a.clientX, b.clientY - a.clientY);
        lastPinchMid = {
          x: (a.clientX + b.clientX) / 2,
          y: (a.clientY + b.clientY) / 2,
        };
      }
    };

    const onTouchMove = (e: TouchEvent) => {
      if (e.touches.length === 2) {
        e.preventDefault();
        const a = e.touches[0];
        const b = e.touches[1];
        const dist = Math.hypot(b.clientX - a.clientX, b.clientY - a.clientY);
        const mid = {
          x: (a.clientX + b.clientX) / 2,
          y: (a.clientY + b.clientY) / 2,
        };
        if (lastPinchDist > 8) {
          const factor = dist / lastPinchDist;
          const dx = mid.x - lastPinchMid.x;
          const dy = mid.y - lastPinchMid.y;
          const tgt = targetRef.current;
          const nextZoom = Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, tgt.zoom * factor));
          const wx = (mid.x - tgt.x) / tgt.zoom;
          const wy = (mid.y - tgt.y) / tgt.zoom;
          setImmediate({
            zoom: nextZoom,
            x: mid.x - wx * nextZoom + dx,
            y: mid.y - wy * nextZoom + dy,
          });
        }
        lastPinchDist = dist;
        lastPinchMid = mid;
      }
    };

    const onTouchEnd = (e: TouchEvent) => {
      if (e.touches.length < 2) {
        activeTouches.clear();
        lastPinchDist = 0;
      }
    };

    window.addEventListener("touchstart", onTouchStart, { passive: false });
    window.addEventListener("touchmove", onTouchMove, { passive: false });
    window.addEventListener("touchend", onTouchEnd, { passive: true });
    window.addEventListener("touchcancel", onTouchEnd, { passive: true });

    return () => {
      window.removeEventListener("wheel", onWheel, { capture: true });
      window.removeEventListener("gesturestart", preventGesture);
      window.removeEventListener("gesturechange", preventGesture);
      window.removeEventListener("gestureend", preventGesture);
      window.removeEventListener("keydown", onKeyDown, { capture: true });
      window.removeEventListener("touchstart", onTouchStart);
      window.removeEventListener("touchmove", onTouchMove);
      window.removeEventListener("touchend", onTouchEnd);
      window.removeEventListener("touchcancel", onTouchEnd);
    };
  }, [zoomAtPoint, animateTo, ensureLoop, setImmediate]);

  return {
    camera,
    cameraRef: currentRef,
    animateTo,
    setImmediate,
    zoomAtPoint,
  };
}
