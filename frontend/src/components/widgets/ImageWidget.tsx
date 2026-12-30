import { useI18n } from "../../lib/i18n";
import { useTheme } from "../../lib/theme";
import type { ImagePayload, ImagePin } from "../../types/workspace";

interface ImageWidgetProps {
  data: ImagePayload;
  onAddOrMovePin: (nx: number, ny: number) => void;
}

export function ImageWidget({ data, onAddOrMovePin }: ImageWidgetProps) {
  const { t } = useI18n();
  const { theme } = useTheme();
  const isDark = theme === "dark";

  const handleClick = (e: React.MouseEvent<HTMLDivElement>) => {
    const rect = e.currentTarget.getBoundingClientRect();
    const nx = Math.max(0.06, Math.min(0.94, (e.clientX - rect.left) / rect.width));
    const ny = Math.max(0.08, Math.min(0.92, (e.clientY - rect.top) / rect.height));
    onAddOrMovePin(nx, ny);
  };

  return (
    <div
      onClick={handleClick}
      title={t.imageClickPinTitle}
      className="relative flex h-full w-full cursor-crosshair items-center justify-center overflow-hidden bg-slate-100/90 p-3 dark:bg-[#0a0d13]/85"
    >
      {data.src === "builtin:topology" ? (
        <BuiltinTopologyDiagram isDark={isDark} />
      ) : (
        <img
          src={data.src}
          alt={data.filename}
          draggable={false}
          className="max-h-full max-w-full rounded-lg object-contain"
        />
      )}

      {/* Collaborative Pointer Pins */}
      {data.pins.map((pin: ImagePin) => (
        <div
          key={pin.id}
          style={{ left: `${pin.nx * 100}%`, top: `${pin.ny * 100}%` }}
          className="pointer-events-none absolute -translate-x-1 -translate-y-1 transition-all duration-200"
        >
          <svg
            width="16"
            height="16"
            viewBox="0 0 18 18"
            fill="none"
            className="drop-shadow-[0_2px_6px_rgba(0,0,0,0.5)]"
          >
            <path
              d="M2.2 1.8L15.4 7.1L9.6 9.3L7.4 15.1L2.2 1.8Z"
              fill={pin.color}
              stroke={isDark ? "#090b10" : "#ffffff"}
              strokeWidth="1.2"
              strokeLinejoin="round"
            />
          </svg>
          <div
            style={{ backgroundColor: pin.color }}
            className="ml-3 -mt-1 inline-flex items-center rounded-full px-2 py-0.5 text-[10px] font-semibold text-slate-950 shadow-lg"
          >
            {pin.peerName}
          </div>
        </div>
      ))}
    </div>
  );
}

function BuiltinTopologyDiagram({ isDark }: { isDark: boolean }) {
  return (
    <svg
      viewBox="0 0 280 175"
      className="h-full w-full max-w-[260px]"
      aria-label="LAN P2P Mesh Topology Diagram"
    >
      <defs>
        <linearGradient id="meshLine" x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" stopColor={isDark ? "#2dd4bf" : "#0d9488"} stopOpacity="0.9" />
          <stop offset="100%" stopColor={isDark ? "#818cf8" : "#6366f1"} stopOpacity="0.9" />
        </linearGradient>
      </defs>

      <line x1="146" y1="38" x2="66" y2="112" stroke="url(#meshLine)" strokeWidth="1.6" />
      <line x1="146" y1="38" x2="210" y2="132" stroke="url(#meshLine)" strokeWidth="1.6" />
      <line x1="66" y1="112" x2="210" y2="132" stroke="url(#meshLine)" strokeWidth="1.6" />

      <HexNode cx={146} cy={38} stroke={isDark ? "#2dd4bf" : "#0d9488"} label="Alice" isDark={isDark} />
      <HexNode cx={66} cy={112} stroke={isDark ? "#38bdf8" : "#0284c7"} label="Bob" isDark={isDark} />
      <HexNode cx={210} cy={132} stroke={isDark ? "#a78bfa" : "#7c3aed"} label="Chen" isDark={isDark} />
    </svg>
  );
}

function HexNode({
  cx,
  cy,
  stroke,
  label,
  isDark,
}: {
  cx: number;
  cy: number;
  stroke: string;
  label: string;
  isDark: boolean;
}) {
  return (
    <g transform={`translate(${cx}, ${cy})`}>
      <polygon
        points="0,-16 14,-8 14,8 0,16 -14,8 -14,-8"
        fill={isDark ? "#161c28" : "#ffffff"}
        stroke={stroke}
        strokeWidth="1.5"
      />
      <line x1="0" y1="0" x2="0" y2="16" stroke={stroke} strokeOpacity="0.4" strokeWidth="1.1" />
      <line x1="-14" y1="-8" x2="0" y2="0" stroke={stroke} strokeOpacity="0.4" strokeWidth="1.1" />
      <line x1="14" y1="-8" x2="0" y2="0" stroke={stroke} strokeOpacity="0.4" strokeWidth="1.1" />
      <text
        y="30"
        textAnchor="middle"
        fill={isDark ? "#94a3b8" : "#475569"}
        fontSize="10"
        fontFamily="JetBrains Mono, monospace"
      >
        {label}
      </text>
    </g>
  );
}
