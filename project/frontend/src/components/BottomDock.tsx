import {
  Code,
  Command,
  Cursor,
  FileText,
  FolderOpen,
  Hand,
  Image as ImageIcon,
  Minus,
  Plus,
  TerminalWindow,
} from "@phosphor-icons/react";
import { IS_MAC, MOD_PREFIX } from "../lib/platform";

export type CanvasTool = "select" | "pan";

interface BottomDockProps {
  tool: CanvasTool;
  zoom: number;
  onSetTool: (tool: CanvasTool) => void;
  onCreateTerminal: () => void;
  onCreateMarkdown: () => void;
  onCreateCode: () => void;
  onCreateImage: () => void;
  onOpenLocalFile: () => void;
  onZoomIn: () => void;
  onZoomOut: () => void;
  onResetOrFitZoom: () => void;
  onOpenCommandPalette: () => void;
}

export function BottomDock({
  tool,
  zoom,
  onSetTool,
  onCreateTerminal,
  onCreateMarkdown,
  onCreateCode,
  onCreateImage,
  onOpenLocalFile,
  onZoomIn,
  onZoomOut,
  onResetOrFitZoom,
  onOpenCommandPalette,
}: BottomDockProps) {
  const zoomPercent = Math.round(zoom * 100);

  return (
    <nav
      aria-label="Workspace creation dock"
      style={{ bottom: "max(1.25rem, env(safe-area-inset-bottom))" }}
      className="pointer-events-none fixed inset-x-0 z-40 flex justify-center px-3"
    >
      <div className="pointer-events-auto hud-capsule flex max-w-[calc(100vw-20px)] items-center gap-0.5 overflow-x-auto px-1.5 sm:gap-1 sm:px-2">
        <DockAction
          icon={<TerminalWindow size={14} />}
          accent="#2dd4bf"
          label="Terminal"
          onClick={onCreateTerminal}
        />
        <DockAction
          icon={<FileText size={14} />}
          accent="#a78bfa"
          label="Markdown"
          onClick={onCreateMarkdown}
        />
        <DockAction
          icon={<Code size={14} />}
          accent="#38bdf8"
          label="Code"
          onClick={onCreateCode}
        />
        <DockAction
          icon={<ImageIcon size={14} />}
          accent="#fb7185"
          label="Image"
          onClick={onCreateImage}
        />

        <button
          type="button"
          onClick={onOpenLocalFile}
          title="Mount a local Markdown, Code, or Image file onto the canvas"
          className="flex h-7 cursor-pointer items-center gap-1 rounded-full px-2 text-[12px] font-medium text-slate-400 transition-colors hover:bg-white/8 hover:text-slate-100"
        >
          <FolderOpen size={14} />
          <span className="hidden sm:inline">Mount</span>
        </button>

        <div className="mx-1 h-4 w-px bg-white/10" aria-hidden="true" />

        {/* Select / Hand Pan Mode */}
        <button
          type="button"
          onClick={() => onSetTool("select")}
          aria-label="Select and interact tool"
          aria-pressed={tool === "select"}
          title="Select / Interact (V)"
          className={`flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors ${
            tool === "select"
              ? "bg-white/12 text-slate-100"
              : "text-slate-400 hover:bg-white/6 hover:text-slate-200"
          }`}
        >
          <Cursor size={14} weight={tool === "select" ? "fill" : "regular"} />
        </button>

        <button
          type="button"
          onClick={() => onSetTool("pan")}
          aria-label="Pan canvas tool"
          aria-pressed={tool === "pan"}
          title="Pan Infinite Canvas (H or hold Space)"
          className={`flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors ${
            tool === "pan"
              ? "bg-white/12 text-slate-100"
              : "text-slate-400 hover:bg-white/6 hover:text-slate-200"
          }`}
        >
          <Hand size={14} weight={tool === "pan" ? "fill" : "regular"} />
        </button>

        <div className="mx-1 h-4 w-px bg-white/10" aria-hidden="true" />

        {/* Smooth Zoom Controls (- / 100% / +) */}
        <div className="flex items-center gap-0.5">
          <button
            type="button"
            onClick={onZoomOut}
            aria-label="Zoom out canvas"
            title="Zoom out (Ctrl -)"
            className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-full text-slate-400 transition-colors hover:bg-white/8 hover:text-slate-100"
          >
            <Minus size={11} weight="bold" />
          </button>
          <button
            type="button"
            onClick={onResetOrFitZoom}
            title="Click to reset zoom to 100% / Fit All (Shortcut: 0)"
            className="font-mono-code flex h-7 min-w-[44px] cursor-pointer items-center justify-center rounded-full px-1.5 text-[11.5px] text-slate-300 transition-colors hover:bg-white/8 hover:text-slate-100"
          >
            {zoomPercent}%
          </button>
          <button
            type="button"
            onClick={onZoomIn}
            aria-label="Zoom in canvas"
            title="Zoom in (Ctrl +)"
            className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-full text-slate-400 transition-colors hover:bg-white/8 hover:text-slate-100"
          >
            <Plus size={11} weight="bold" />
          </button>
        </div>

        {/* Command Palette Trigger */}
        <button
          type="button"
          onClick={onOpenCommandPalette}
          title={`Command Palette (${MOD_PREFIX}K)`}
          className="inner-pill font-mono-code flex shrink-0 cursor-pointer items-center gap-1 px-2 text-[11.5px] text-slate-300 hover:text-slate-100"
        >
          {IS_MAC ? <Command size={12} /> : <span className="text-[10.5px]">Ctrl</span>}
          <span>K</span>
        </button>
      </div>
    </nav>
  );
}

interface DockActionProps {
  icon: React.ReactNode;
  accent: string;
  label: string;
  onClick: () => void;
}

function DockAction({ icon, accent, label, onClick }: DockActionProps) {
  return (
    <button
      type="button"
      onClick={onClick}
      title={`New ${label}`}
      className="group flex h-7 shrink-0 cursor-pointer items-center gap-1 rounded-full px-2 text-[12px] font-medium text-slate-300 transition-colors hover:bg-white/8 hover:text-slate-100 sm:px-2.5"
    >
      <Plus
        size={11}
        weight="bold"
        className="text-slate-500 transition-colors group-hover:text-slate-200"
      />
      <span style={{ color: accent }} className="flex items-center">
        {icon}
      </span>
      <span className="hidden md:inline">{label}</span>
    </button>
  );
}
