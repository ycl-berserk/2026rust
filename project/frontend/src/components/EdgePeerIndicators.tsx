import {
  ArrowDown,
  ArrowLeft,
  ArrowRight,
  ArrowUp,
} from "@phosphor-icons/react";
import { useI18n } from "../lib/i18n";
import { useTheme } from "../lib/theme";
import type { CameraState, PeerInfo } from "../types/workspace";

interface EdgePeerIndicatorsProps {
  peers: PeerInfo[];
  camera: CameraState;
  viewportWidth: number;
  viewportHeight: number;
  onJumpToPeer: (peer: PeerInfo) => void;
}

export function EdgePeerIndicators({
  peers,
  camera,
  viewportWidth,
  viewportHeight,
  onJumpToPeer,
}: EdgePeerIndicatorsProps) {
  const { t } = useI18n();
  const { theme } = useTheme();
  if (viewportWidth === 0 || viewportHeight === 0) return null;

  const isDark = theme === "dark";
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

        const clampedX = Math.max(padX, Math.min(viewportWidth - 110, sx - 44));
        const clampedY = Math.max(padTop, Math.min(viewportHeight - padBottom, sy - 14));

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
              backgroundColor: isDark
                ? "rgba(16, 19, 27, 0.88)"
                : "rgba(255, 255, 255, 0.92)",
              boxShadow: isDark
                ? `0 6px 20px -4px rgba(0,0,0,0.65), 0 0 14px -4px ${peer.color}55`
                : `0 6px 18px -4px rgba(15,23,42,0.16), 0 0 12px -4px ${peer.color}44`,
            }}
            title={t.jumpToPeer(peer.name, peer.activity)}
            className="pointer-events-auto fixed flex h-7 cursor-pointer items-center gap-1.5 rounded-full border px-2.5 text-[11.5px] font-medium backdrop-blur-md transition-transform hover:scale-105"
          >
            {dir === "left" && (
              <ArrowLeft size={11} weight="bold" style={{ color: peer.color }} />
            )}
            <span
              className="h-1.5 w-1.5 rounded-full"
              style={{ backgroundColor: peer.color }}
            />
            <span className="text-slate-800 dark:text-slate-100">{peer.name}</span>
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
