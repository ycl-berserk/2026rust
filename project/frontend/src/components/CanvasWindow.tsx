import { useRef, useState } from "react";
import { ChatCircleText, LinkSimple, X } from "@phosphor-icons/react";
import { CommentDrawer } from "./CommentDrawer";
import type {
  CanvasWidget,
  WidgetScrollPresence,
  WidgetType,
} from "../types/workspace";

const ACCENT_BY_TYPE: Record<WidgetType, string> = {
  terminal: "#2dd4bf",
  markdown: "#a78bfa",
  code: "#38bdf8",
  image: "#fb7185",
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
  onAddComment: (body: string, anchor: string | null) => void;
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

  const accent = ACCENT_BY_TYPE[widget.type];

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

  const borderGlowStyle: React.CSSProperties | undefined = followedAccent
    ? {
        borderColor: `${followedAccent}99`,
        boxShadow: `0 0 0 1px ${followedAccent}33, 0 0 36px -6px ${followedAccent}44, 0 24px 60px -14px rgba(0,0,0,0.82)`,
      }
    : isSelected
      ? {
          borderColor: `${accent}88`,
          boxShadow: `0 0 0 1px ${accent}2a, 0 0 32px -6px ${accent}38, 0 24px 60px -14px rgba(0,0,0,0.8)`,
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
      {/* Ultra-slim 36px Glass Header */}
      <div
        onPointerDown={handleHeaderPointerDown}
        onPointerMove={handleHeaderPointerMove}
        onPointerUp={handleHeaderPointerUp}
        className="flex h-9 shrink-0 cursor-grab items-center justify-between gap-2 border-b border-white/[0.07] bg-white/[0.02] px-3 active:cursor-grabbing"
      >
        <div className="flex min-w-0 items-center gap-2">
          <span
            className="h-2 w-2 shrink-0 rounded-full"
            style={{
              backgroundColor: accent,
              boxShadow: `0 0 10px ${accent}aa`,
            }}
          />
          <span className="font-mono-code truncate text-[12px] font-medium text-slate-200">
            {widget.title}
          </span>
        </div>

        <div className="flex shrink-0 items-center gap-1.5">
          {headerActions}

          {/* Non-Destructive Review Comments Pill (works on Terminal, Markdown, Code, Image) */}
          <button
            type="button"
            onClick={() => setCommentsOpen((v) => !v)}
            title="Review comments (comment without modifying content)"
            className={`inner-pill flex cursor-pointer items-center gap-1 px-2 text-[11px] font-medium ${
              commentsOpen
                ? "border-amber-400/50 bg-amber-500/15 text-amber-200"
                : openCommentCount > 0
                  ? "border-amber-400/35 bg-amber-500/10 text-amber-200"
                  : "text-slate-400 hover:text-slate-200"
            }`}
          >
            <ChatCircleText size={11} weight={openCommentCount > 0 ? "fill" : "regular"} />
            {openCommentCount > 0 && (
              <span className="font-mono-code text-[10.5px]">
                {openCommentCount}
              </span>
            )}
          </button>

          {widget.type !== "image" && (
            <button
              type="button"
              onClick={onToggleSyncScroll}
              title={
                widget.syncScroll
                  ? "Sync Scroll ON — 同步此窗口的滚动条位置（内容编辑本身始终实时同步）"
                  : "开启 Sync Scroll — 仅同步此窗口的滚动条位置（关闭时各自独立滚动，内容仍实时同步）"
              }
              className={`inner-pill flex cursor-pointer items-center gap-1 px-2 text-[11px] font-medium ${
                widget.syncScroll
                  ? "border-teal-400/60 bg-teal-400/20 text-teal-200 shadow-[0_0_12px_-2px_rgba(45,212,191,0.5)]"
                  : "text-slate-400 hover:text-slate-200"
              }`}
            >
              <LinkSimple size={11} weight="bold" />
              <span>{widget.syncScroll ? "Sync ON" : "Sync"}</span>
            </button>
          )}

          <button
            type="button"
            onClick={onClose}
            aria-label={`Close ${widget.title}`}
            className="flex h-5 w-5 cursor-pointer items-center justify-center rounded-full text-slate-500 opacity-0 transition-opacity hover:bg-white/10 hover:text-slate-200 group-hover/win:opacity-100"
          >
            <X size={11} weight="bold" />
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
              aria-label="Collaborator scroll positions"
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
                        backgroundColor: "rgba(18, 17, 15, 0.92)",
                        color: p.color,
                      }}
                      title={`Click to scroll to ${p.peerName}'s current position`}
                      className="font-mono-code cursor-pointer whitespace-nowrap rounded-full border px-2 py-0.5 text-[10.5px] font-medium shadow-lg transition-transform hover:scale-105"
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
        title="Drag to resize window"
        className="absolute bottom-0 right-0 z-20 h-4 w-4 cursor-nwse-resize"
      >
        <svg
          width="10"
          height="10"
          viewBox="0 0 10 10"
          className="absolute bottom-1 right-1 text-white/20 transition-colors group-hover/win:text-white/45"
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
