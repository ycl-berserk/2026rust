import { useState } from "react";
import {
  ArrowCounterClockwise,
  Check,
  PaperPlaneTilt,
  PushPin,
  X,
} from "@phosphor-icons/react";
import { useI18n } from "../lib/i18n";
import type { WidgetComment } from "../types/workspace";

interface CommentDrawerProps {
  comments: WidgetComment[];
  suggestedAnchor?: string | null;
  onAddComment: (body: string, anchor: string | null) => Promise<boolean>;
  onToggleResolve: (commentId: string, resolved: boolean) => void;
  onClose: () => void;
}

export function CommentDrawer({
  comments,
  suggestedAnchor,
  onAddComment,
  onToggleResolve,
  onClose,
}: CommentDrawerProps) {
  const { t } = useI18n();
  const [draft, setDraft] = useState("");
  const [sending, setSending] = useState(false);
  const [useAnchor, setUseAnchor] = useState(true);
  const [showResolved, setShowResolved] = useState(false);

  const visibleComments = showResolved
    ? comments
    : comments.filter((c) => !c.resolved);

  const activeAnchor = useAnchor && suggestedAnchor ? suggestedAnchor : null;

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    const text = draft.trim();
    if (!text || sending) return;
    setSending(true);
    try {
      if (await onAddComment(text, activeAnchor)) {
        // A late response must not clear the next comment being typed.
        setDraft(current => current === draft ? "" : current);
      }
    } finally {
      setSending(false);
    }
  };

  return (
    <aside
      data-allow-native-scroll="true"
      onPointerDown={(e) => e.stopPropagation()}
      className="flex h-full w-64 shrink-0 flex-col border-l border-slate-900/10 bg-slate-50/95 text-[12px] dark:border-white/[0.08] dark:bg-[#0e121b]/95"
    >
      {/* Header */}
      <div className="flex items-center justify-between border-b border-slate-900/[0.08] px-3 py-2 dark:border-white/[0.07]">
        <div className="flex items-center gap-1.5">
          <span className="font-semibold text-slate-900 dark:text-slate-100">
            {t.commentsHeader}
          </span>
          <span className="rounded-full bg-slate-900/6 px-1.5 py-0.2 text-[10px] text-slate-500 dark:bg-white/[0.06] dark:text-slate-400">
            {t.readOnlyBadge}
          </span>
        </div>
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() => setShowResolved((v) => !v)}
            className="cursor-pointer rounded-full px-2 py-0.5 text-[10.5px] text-slate-500 hover:bg-slate-900/6 hover:text-slate-800 dark:text-slate-400 dark:hover:bg-white/8 dark:hover:text-slate-200"
          >
            {showResolved ? t.hideDone : t.showAll}
          </button>
          <button
            type="button"
            onClick={onClose}
            aria-label={t.closeComments}
            className="flex h-5 w-5 cursor-pointer items-center justify-center rounded-full text-slate-400 hover:bg-slate-900/8 hover:text-slate-800 dark:text-slate-500 dark:hover:bg-white/10 dark:hover:text-slate-200"
          >
            <X size={11} />
          </button>
        </div>
      </div>

      {/* Thread List */}
      <div className="tcanvas-scroll flex-1 space-y-2 overflow-y-auto p-2.5 select-text">
        {visibleComments.length === 0 ? (
          <div className="py-8 text-center text-[11.5px] leading-relaxed text-slate-400 dark:text-slate-500">
            {showResolved ? t.noComments : t.noOpenComments}
            <br />
            {t.commentsSubHint}
          </div>
        ) : (
          visibleComments.map((c) => (
            <div
              key={c.id}
              className={`rounded-xl border p-2.5 transition-opacity ${
                c.resolved
                  ? "border-slate-900/6 bg-slate-900/[0.02] opacity-60 dark:border-white/[0.05] dark:bg-white/[0.015]"
                  : "border-slate-900/10 bg-white dark:border-white/[0.08] dark:bg-white/[0.03]"
              }`}
            >
              <div className="mb-1 flex items-center justify-between gap-1">
                <div className="flex min-w-0 items-center gap-1.5">
                  <span
                    className="h-2 w-2 shrink-0 rounded-full"
                    style={{ backgroundColor: c.authorColor }}
                  />
                  <span className="truncate font-medium text-slate-800 dark:text-slate-200">
                    {c.authorName}
                  </span>
                  {c.anchor && (
                    <span className="font-mono-code shrink-0 rounded-full bg-amber-500/15 px-1.5 py-0.2 text-[9.5px] text-amber-700 dark:text-amber-300">
                      {c.anchor}
                    </span>
                  )}
                </div>

                <button
                  type="button"
                  onClick={() => onToggleResolve(c.id, !c.resolved)}
                  title={c.resolved ? t.reopenComment : t.resolveComment}
                  className="flex h-5 w-5 shrink-0 cursor-pointer items-center justify-center rounded-full text-slate-400 hover:bg-slate-900/8 hover:text-emerald-600 dark:hover:bg-white/10 dark:hover:text-emerald-300"
                >
                  {c.resolved ? (
                    <ArrowCounterClockwise size={11} />
                  ) : (
                    <Check size={11} weight="bold" />
                  )}
                </button>
              </div>
              <p className="whitespace-pre-wrap break-words text-[13px] leading-relaxed text-slate-700 dark:text-slate-200">
                {c.body}
              </p>
            </div>
          ))
        )}
      </div>

      {/* Composer */}
      <form
        onSubmit={submit}
        className="border-t border-slate-900/[0.08] bg-white/70 p-2.5 dark:border-white/[0.07] dark:bg-white/[0.02]"
      >
        {suggestedAnchor && (
          <div className="mb-1.5 flex items-center justify-between">
            <button
              type="button"
              onClick={() => setUseAnchor((v) => !v)}
              className={`flex cursor-pointer items-center gap-1 rounded-full px-2 py-0.5 text-[10.5px] transition-colors ${
                useAnchor
                  ? "bg-amber-500/15 text-amber-700 dark:text-amber-300"
                  : "bg-slate-900/6 text-slate-500 dark:bg-white/5"
              }`}
            >
              <PushPin size={10} />
              <span className="font-mono-code">
                {useAnchor ? t.anchorLabel(suggestedAnchor) : t.generalComment}
              </span>
            </button>
          </div>
        )}
        <div className="flex items-center gap-1.5">
          <input
            value={draft}
            onChange={(e) => setDraft(e.target.value)}
            placeholder={t.commentPlaceholder}
            className="h-8 flex-1 rounded-xl border border-slate-900/12 bg-white px-2.5 text-[12px] text-slate-900 placeholder-slate-400 outline-none focus:border-teal-500 dark:border-white/10 dark:bg-black/35 dark:text-slate-100 dark:placeholder-slate-500 dark:focus:border-teal-400/50"
          />
          <button
            type="submit"
            disabled={sending || !draft.trim()}
            aria-label={t.sendComment}
            className="flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center rounded-xl bg-teal-600/15 text-teal-700 transition-colors hover:bg-teal-600/25 disabled:cursor-not-allowed disabled:opacity-40 dark:bg-teal-500/20 dark:text-teal-200 dark:hover:bg-teal-500/30"
          >
            <PaperPlaneTilt size={13} weight="fill" />
          </button>
        </div>
      </form>
    </aside>
  );
}
