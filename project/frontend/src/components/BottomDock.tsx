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
import { useI18n } from "../lib/i18n";
import { IS_MAC, MOD_PREFIX } from "../lib/platform";
import { useTheme } from "../lib/theme";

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
  const { t } = useI18n();
  const { theme } = useTheme();
  const zoomPercent = Math.round(zoom * 100);
  const dark = theme === "dark";

  return (
    <nav
      aria-label={t.dockAria}
      style={{ bottom: "max(1.25rem, env(safe-area-inset-bottom))" }}
      className="pointer-events-none fixed inset-x-0 z-40 flex justify-center px-3"
    >
      <div className="pointer-events-auto hud-capsule flex max-w-[calc(100vw-20px)] items-center gap-0.5 overflow-x-auto px-1.5 sm:gap-1 sm:px-2">
        <DockAction
          icon={<TerminalWindow size={14} />}
          accent={dark ? "#2dd4bf" : "#0d9488"}
          label={t.dockTerminal}
          title={t.dockNewPrefix(t.dockTerminal)}
          onClick={onCreateTerminal}
        />
        <DockAction
          icon={<FileText size={14} />}
          accent={dark ? "#a78bfa" : "#7c3aed"}
          label={t.dockMarkdown}
          title={t.dockNewPrefix(t.dockMarkdown)}
          onClick={onCreateMarkdown}
        />
        <DockAction
          icon={<Code size={14} />}
          accent={dark ? "#38bdf8" : "#0284c7"}
          label={t.dockCode}
          title={t.dockNewPrefix(t.dockCode)}
          onClick={onCreateCode}
        />
        <DockAction
          icon={<ImageIcon size={14} />}
          accent={dark ? "#fb7185" : "#e11d48"}
          label={t.dockImage}
          title={t.dockNewPrefix(t.dockImage)}
          onClick={onCreateImage}
        />

        <button
          type="button"
          onClick={onOpenLocalFile}
          title={t.dockMountTitle}
          className="flex h-7 cursor-pointer items-center gap-1 rounded-full px-2 text-[12px] font-medium text-slate-600 transition-colors hover:bg-slate-900/6 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-white/8 dark:hover:text-slate-100"
        >
          <FolderOpen size={14} />
          <span className="hidden sm:inline">{t.dockMount}</span>
        </button>

        <div className="mx-1 h-4 w-px bg-slate-900/10 dark:bg-white/10" aria-hidden="true" />

        {/* Select / Hand Pan Mode */}
        <button
          type="button"
          onClick={() => onSetTool("select")}
          aria-label={t.toolSelect}
          aria-pressed={tool === "select"}
          title={t.toolSelect}
          className={`flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors ${
            tool === "select"
              ? "bg-slate-900/10 text-slate-900 dark:bg-white/12 dark:text-slate-100"
              : "text-slate-500 hover:bg-slate-900/6 hover:text-slate-800 dark:text-slate-400 dark:hover:bg-white/6 dark:hover:text-slate-200"
          }`}
        >
          <Cursor size={14} weight={tool === "select" ? "fill" : "regular"} />
        </button>

        <button
          type="button"
          onClick={() => onSetTool("pan")}
          aria-label={t.toolPan}
          aria-pressed={tool === "pan"}
          title={t.toolPan}
          className={`flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors ${
            tool === "pan"
              ? "bg-slate-900/10 text-slate-900 dark:bg-white/12 dark:text-slate-100"
              : "text-slate-500 hover:bg-slate-900/6 hover:text-slate-800 dark:text-slate-400 dark:hover:bg-white/6 dark:hover:text-slate-200"
          }`}
        >
          <Hand size={14} weight={tool === "pan" ? "fill" : "regular"} />
        </button>

        <div className="mx-1 h-4 w-px bg-slate-900/10 dark:bg-white/10" aria-hidden="true" />

        {/* Smooth Zoom Controls (- / 100% / +) */}
        <div className="flex items-center gap-0.5">
          <button
            type="button"
            onClick={onZoomOut}
            aria-label={t.zoomOut}
            title={t.zoomOut}
            className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-full text-slate-500 transition-colors hover:bg-slate-900/6 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-white/8 dark:hover:text-slate-100"
          >
            <Minus size={11} weight="bold" />
          </button>
          <button
            type="button"
            onClick={onResetOrFitZoom}
            title={t.zoomReset}
            className="font-mono-code flex h-7 min-w-[44px] cursor-pointer items-center justify-center rounded-full px-1.5 text-[11.5px] text-slate-600 transition-colors hover:bg-slate-900/6 hover:text-slate-900 dark:text-slate-300 dark:hover:bg-white/8 dark:hover:text-slate-100"
          >
            {zoomPercent}%
          </button>
          <button
            type="button"
            onClick={onZoomIn}
            aria-label={t.zoomIn}
            title={t.zoomIn}
            className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-full text-slate-500 transition-colors hover:bg-slate-900/6 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-white/8 dark:hover:text-slate-100"
          >
            <Plus size={11} weight="bold" />
          </button>
        </div>

        {/* Command Palette Trigger */}
        <button
          type="button"
          onClick={onOpenCommandPalette}
          title={t.commandPaletteTitle(MOD_PREFIX)}
          className="inner-pill font-mono-code flex shrink-0 cursor-pointer items-center gap-1 px-2 text-[11.5px] text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-slate-100"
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
  title: string;
  onClick: () => void;
}

function DockAction({ icon, accent, label, title, onClick }: DockActionProps) {
  return (
    <button
      type="button"
      onClick={onClick}
      title={title}
      className="group flex h-7 shrink-0 cursor-pointer items-center gap-1 rounded-full px-2 text-[12px] font-medium text-slate-700 transition-colors hover:bg-slate-900/6 hover:text-slate-950 sm:px-2.5 dark:text-slate-300 dark:hover:bg-white/8 dark:hover:text-slate-100"
    >
      <Plus
        size={11}
        weight="bold"
        className="text-slate-400 transition-colors group-hover:text-slate-700 dark:text-slate-500 dark:group-hover:text-slate-200"
      />
      <span style={{ color: accent }} className="flex items-center">
        {icon}
      </span>
      <span className="hidden md:inline">{label}</span>
    </button>
  );
}
