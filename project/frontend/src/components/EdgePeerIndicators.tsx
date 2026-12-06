import {
  ArrowDown,
  ArrowLeft,
  ArrowRight,
  ArrowUp,
} from "@phosphor-icons/react";
import type { CameraState, PeerInfo } from "../types/workspace";

interface EdgePeerIndicatorsProps {
  peers: PeerInfo[];
  camera: CameraState;
  viewportWidth: number;
  viewportHeight: number;
  onJumpToPeer: (peer: PeerInfo) => void;
}

/**
 * Replaces a bulky permanent minimap with ultra-minimal edge pills (e.g. `● Chen →`)
 * that only appear when a collaborator is working outside your current viewport.
 */
export function EdgePeerIndicators({
  peers,
  camera,
  viewportWidth,
  viewportHeight,
  onJumpToPeer,
}: EdgePeerIndicatorsProps) {
  if (viewportWidth === 0 || viewportHeight === 0) return null;

  const padX = 20;
  const padTop = 76;
  const padBottom = 80;

  return (
    <div className="pointer-events-none fixed inset-0 z-30">
      {peers.map((peer) => {
        const sx = peer.worldX * camera.zoom + camera.x;
        const sy = peer.worldY * camera.zoom + camera.y;

        const isVisible =
          sx >= 16 &&
          sx <= viewportWidth - 16 &&
          sy >= 60 &&
          sy <= viewportHeight - 64;

        if (isVisible) return null;

        const clampedX = Math.max(
          padX,
          Math.min(viewportWidth - 110, sx - 44)
        );
        const clampedY = Math.max(
          padTop,
          Math.min(viewportHeight - padBottom, sy - 14)
        );

        let dir: "left" | "right" | "up" | "down" = "right";
        let style: React.CSSProperties = { top: clampedY, left: clampedX };

        if (sx > viewportWidth - 16) {
          dir = "right";
          style = { right: 16, top: clampedY };
        } else if (sx < 16) {
          dir = "left";
          style = { left: 16, top: clampedY };
        } else if (sy < 60) {
          dir = "up";
          style = { top: 68, left: clampedX };
        } else {
          dir = "down";
          style = { bottom: 72, left: clampedX };
        }

        return (
          <button
            key={peer.id}
            type="button"
            onClick={() => onJumpToPeer(peer)}
            style={{
              ...style,
              borderColor: `${peer.color}55`,
              backgroundColor: "rgba(16, 19, 27, 0.85)",
              boxShadow: `0 6px 20px -4px rgba(0,0,0,0.65), 0 0 14px -4px ${peer.color}55`,
            }}
            title={`Jump to ${peer.name} (${peer.activity})`}
            className="pointer-events-auto fixed flex h-7 cursor-pointer items-center gap-1.5 rounded-full border px-2.5 text-[11.5px] font-medium backdrop-blur-md transition-transform hover:scale-105"
          >
            {dir === "left" && (
              <ArrowLeft size={11} weight="bold" style={{ color: peer.color }} />
            )}
            <span
              className="h-1.5 w-1.5 rounded-full"
              style={{ backgroundColor: peer.color }}
            />
            <span style={{ color: "#e9d5ff" }}>{peer.name}</span>
            {dir === "right" && (
              <ArrowRight size={11} weight="bold" style={{ color: peer.color }} />
            )}
            {dir === "up" && (
              <ArrowUp size={11} weight="bold" style={{ color: peer.color }} />
            )}
            {dir === "down" && (
              <ArrowDown size={11} weight="bold" style={{ color: peer.color }} />
            )}
          </button>
        );
      })}
    </div>
  );
}
