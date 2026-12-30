import { useRef, useState } from "react";
import { localRoom } from "../lib/bridge";
import { ChatCircleText, LinkSimple, X } from "@phosphor-icons/react";
import { useI18n } from "../lib/i18n";
import { useTheme } from "../lib/theme";
import { CommentDrawer } from "./CommentDrawer";
import type {
  CanvasWidget,
  WidgetScrollPresence,
  WidgetType,
} from "../types/workspace";

const DARK_ACCENT_BY_TYPE: Record<WidgetType, string> = {
  terminal: "#2dd4bf",
  markdown: "#a78bfa",
  code: "#38bdf8",
  image: "#fb7185",
};

const LIGHT_ACCENT_BY_TYPE: Record<WidgetType, string> = {
  terminal: "#0d9488",
  markdown: "#7c3aed",
  code: "#0284c7",
  image: "#e11d48",
};

interface CanvasWindowProps {
  widget: CanvasWidget;
  isSelected: boolean;
  followedAccent?: string | null;
  zoom: number;
  scrollPresences: WidgetScrollPresence[];
  suggestedCommentAnchor?: string | null;
  headerActions?: React.ReactNode;
  children: React.ReactNode;
  onSelect: () => void;
  onMove: (x: number, y: number) => void;
  onResize: (width: number, height: number) => void;
  onToggleSyncScroll: () => void;
  onAddComment: (body: string, anchor: string | null) => Promise<boolean>;
  onToggleResolveComment: (commentId: string, resolved: boolean) => void;
  onClose: () => void;
  onJumpToPresence?: (presence: WidgetScrollPresence) => void;
}

export function CanvasWindow({
  widget,
  isSelected,
  followedAccent,
  zoom,
  scrollPresences,
  suggestedCommentAnchor,
  headerActions,
  children,
  onSelect,
  onMove,
  onResize,
  onToggleSyncScroll,
  onAddComment,
  onToggleResolveComment,
  onClose,
  onJumpToPresence,
}: CanvasWindowProps) {
  const { t } = useI18n();
  const { theme } = useTheme();
  const [commentsOpen, setCommentsOpen] = useState(false);
  const openCommentCount = widget.comments.filter((c) => !c.resolved).length;
  const dragRef = useRef<{
    startX: number;
    startY: number;
    origX: number;
    origY: number;
  } | null>(null);

  const resizeRef = useRef<{
    startX: number;
    startY: number;
    origW: number;
    origH: number;
  } | null>(null);

  const isDark = theme === "dark";
  const accent = (isDark ? DARK_ACCENT_BY_TYPE : LIGHT_ACCENT_BY_TYPE)[widget.type];

  const handleHeaderPointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    if ((e.target as HTMLElement).closest("button, input")) return;
    e.stopPropagation();
    onSelect();
    e.currentTarget.setPointerCapture(e.pointerId);
    dragRef.current = {
      startX: e.clientX,
      startY: e.clientY,
      origX: widget.x,
      origY: widget.y,
    };
  };

  const handleHeaderPointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!dragRef.current) return;
    e.stopPropagation();
    const dx = (e.clientX - dragRef.current.startX) / zoom;
    const dy = (e.clientY - dragRef.current.startY) / zoom;
    onMove(
      Math.round(dragRef.current.origX + dx),
      Math.round(dragRef.current.origY + dy)
    );
  };

  const handleHeaderPointerUp = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!dragRef.current) return;
    e.stopPropagation();
    dragRef.current = null;
  };

  const handleResizePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    e.stopPropagation();
    onSelect();
    e.currentTarget.setPointerCapture(e.pointerId);
    resizeRef.current = {
      startX: e.clientX,
      startY: e.clientY,
      origW: widget.width,
      origH: widget.height,
    };
  };

  const handleResizePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!resizeRef.current) return;
    e.stopPropagation();
    const dx = (e.clientX - resizeRef.current.startX) / zoom;
    const dy = (e.clientY - resizeRef.current.startY) / zoom;
    onResize(
      Math.max(240, Math.round(resizeRef.current.origW + dx)),
      Math.max(170, Math.round(resizeRef.current.origH + dy))
    );
  };

  const handleResizePointerUp = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!resizeRef.current) return;
    e.stopPropagation();
    resizeRef.current = null;
  };

  const shadowDepth = isDark
    ? "0 24px 60px -14px rgba(0,0,0,0.8)"
    : "0 20px 46px -14px rgba(15,23,42,0.18)";

  const borderGlowStyle: React.CSSProperties | undefined = followedAccent
    ? {
        borderColor: `${followedAccent}99`,
        boxShadow: `0 0 0 1px ${followedAccent}33, 0 0 32px -6px ${followedAccent}40, ${shadowDepth}`,
      }
    : isSelected
      ? {
          borderColor: `${accent}88`,
          boxShadow: `0 0 0 1px ${accent}2a, 0 0 28px -6px ${accent}32, ${shadowDepth}`,
        }
      : undefined;

  return (
    <section
      aria-label={widget.title}
      onPointerDown={(e) => {
        e.stopPropagation();
        onSelect();
      }}
      style={{
        transform: `translate3d(${widget.x}px, ${widget.y}px, 0)`,
        width: widget.width,
        height: widget.height,
        zIndex: widget.zIndex,
        ...borderGlowStyle,
      }}
      className="window-surface group/win absolute left-0 top-0 flex flex-col overflow-hidden rounded-2xl"
    >
      {/* Glass Header */}
      <div
        onPointerDown={handleHeaderPointerDown}
        onPointerMove={handleHeaderPointerMove}
        onPointerUp={handleHeaderPointerUp}
        className="flex h-11 shrink-0 cursor-grab items-center justify-between gap-2.5 border-b border-slate-900/[0.08] bg-slate-900/[0.025] px-3.5 active:cursor-grabbing dark:border-white/[0.07] dark:bg-white/[0.02]"
      >
        <div className="flex min-w-0 items-center gap-2">
          <span
            className="h-2.5 w-2.5 shrink-0 rounded-full"
            style={{
              backgroundColor: accent,
              boxShadow: `0 0 8px ${accent}99`,
            }}
          />
          <span className="font-mono-code truncate text-[13.5px] font-semibold text-slate-800 dark:text-slate-100">
            {widget.type === "terminal" && widget.title.startsWith("shell · @")
              ? `shell · @${widget.data.session.host || widget.data.ownerName}`
              : widget.title}
          </span>
        </div>

        <div className="flex shrink-0 items-center gap-1.5">
          {headerActions}

          {/* Non-Destructive Review Comments Pill */}
          <button
            type="button"
            onClick={() => setCommentsOpen((v) => !v)}
            title={t.commentsTitle}
            className={`inner-pill flex cursor-pointer items-center gap-1.5 px-2.5 text-[12.5px] font-medium ${
              commentsOpen
                ? "border-amber-500/50 bg-amber-500/15 text-amber-700 dark:border-amber-400/50 dark:text-amber-200"
                : openCommentCount > 0
                  ? "border-amber-500/35 bg-amber-500/10 text-amber-700 dark:border-amber-400/35 dark:text-amber-200"
                  : "text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-slate-100"
            }`}
          >
            <ChatCircleText size={14} weight={openCommentCount > 0 ? "fill" : "regular"} />
            {openCommentCount > 0 && (
              <span className="font-mono-code text-[12px]">
                {openCommentCount}
              </span>
            )}
          </button>

          {!localRoom && widget.type !== "image" && (
            <button
              type="button"
              onClick={onToggleSyncScroll}
              title={widget.syncScroll ? t.syncOnTitle : t.syncOffTitle}
              className={`inner-pill flex cursor-pointer items-center gap-1.5 px-2.5 text-[12.5px] font-medium ${
                widget.syncScroll
                  ? "border-teal-500/55 bg-teal-500/15 text-teal-700 shadow-[0_0_10px_-2px_rgba(20,184,166,0.35)] dark:border-teal-400/60 dark:bg-teal-400/20 dark:text-teal-200"
                  : "text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-slate-100"
              }`}
            >
              <LinkSimple size={14} weight="bold" />
              <span>{widget.syncScroll ? t.syncOn : t.syncOff}</span>
            </button>
          )}

          <button
            type="button"
            onClick={onClose}
            aria-label={t.closeWindow(widget.title)}
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full text-slate-500 opacity-70 transition-opacity hover:bg-slate-900/10 hover:text-slate-900 hover:opacity-100 group-hover/win:opacity-100 dark:text-slate-400 dark:hover:bg-white/10 dark:hover:text-slate-100"
          >
            <X size={14} weight="bold" />
          </button>
        </div>
      </div>

      {/* Main Widget Body + Optional Non-Destructive Comment Panel */}
      <div className="relative flex min-h-0 flex-1 overflow-hidden">
        <div className="relative min-h-0 flex-1 overflow-hidden">
          {children}

          {/* Multi-user Scroll Presence Gutter */}
          {scrollPresences.length > 0 && (
            <div
              aria-label={t.scrollPresenceAria}
              className="pointer-events-none absolute inset-y-2 right-1.5 z-20 w-2"
            >
              {scrollPresences.map((p) => {
                const pct = Math.max(8, Math.min(88, p.scrollRatio * 100));
                return (
                  <div
                    key={`${p.peerId}-${p.widgetId}`}
                    style={{ top: `${pct}%` }}
                    className="pointer-events-auto absolute right-0 flex -translate-y-1/2 items-center gap-1.5"
                  >
                    <button
                      type="button"
                      onClick={() => onJumpToPresence?.(p)}
                      style={{
                        borderColor: `${p.color}66`,
                        backgroundColor: isDark
                          ? "rgba(18, 17, 15, 0.92)"
                          : "rgba(255, 255, 255, 0.95)",
                        color: p.color,
                      }}
                      title={t.jumpToPeerPos(p.peerName)}
                      className="font-mono-code cursor-pointer whitespace-nowrap rounded-full border px-2 py-0.5 text-[10.5px] font-medium shadow-md transition-transform hover:scale-105"
                    >
                      {p.label}
                    </button>
                    <span
                      className="h-9 w-1.5 rounded-full"
                      style={{
                        backgroundColor: p.color,
                        boxShadow: `0 0 10px ${p.color}bb`,
                      }}
                    />
                  </div>
                );
              })}
            </div>
          )}
        </div>

        {commentsOpen && (
          <CommentDrawer
            comments={widget.comments}
            suggestedAnchor={suggestedCommentAnchor}
            onAddComment={onAddComment}
            onToggleResolve={onToggleResolveComment}
            onClose={() => setCommentsOpen(false)}
          />
        )}
      </div>

      {/* Corner Resize Handle */}
      <div
        onPointerDown={handleResizePointerDown}
        onPointerMove={handleResizePointerMove}
        onPointerUp={handleResizePointerUp}
        title={t.resizeWindow}
        className="absolute bottom-0 right-0 z-20 h-4 w-4 cursor-nwse-resize"
      >
        <svg
          width="10"
          height="10"
          viewBox="0 0 10 10"
          className="absolute bottom-1 right-1 text-slate-900/20 transition-colors group-hover/win:text-slate-900/45 dark:text-white/20 dark:group-hover/win:text-white/45"
        >
          <path
            d="M9 1L1 9M9 5L5 9"
            stroke="currentColor"
            strokeWidth="1.2"
            strokeLinecap="round"
          />
        </svg>
      </div>
    </section>
  );
}
