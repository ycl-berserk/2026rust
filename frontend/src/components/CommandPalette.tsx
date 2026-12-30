import { useEffect, useMemo, useState } from "react";
import {
  ArrowsOutSimple,
  Code,
  FileText,
  FloppyDisk,
  FolderOpen,
  Image as ImageIcon,
  MagnifyingGlass,
  ShieldWarning,
  TerminalWindow,
  UsersThree,
} from "@phosphor-icons/react";
import { useI18n } from "../lib/i18n";
import { localRoom } from "../lib/bridge";
import { MOD_PREFIX } from "../lib/platform";
import type { PeerInfo } from "../types/workspace";

export interface PaletteCommand {
  id: string;
  label: string;
  hint?: string;
  category: string;
  icon: React.ReactNode;
  run: () => void;
}

interface CommandPaletteProps {
  open: boolean;
  initialQuery?: string;
  peers: PeerInfo[];
  onClose: () => void;
  onExecuteTuiCommand: (raw: string) => boolean;
  onCreateTerminal: () => void;
  onCreateMarkdown: () => void;
  onCreateCode: () => void;
  onCreateImage: () => void;
  onOpenFilePicker: () => void;
  onSaveAll: () => void;
  onFitAll: () => void;
  onFollowPeer: (peerId: string) => void;
  onRequestHostShell: () => void;
  onKillAllLocalShells: () => void;
}

export function CommandPalette({
  open,
  initialQuery = "",
  peers,
  onClose,
  onExecuteTuiCommand,
  onCreateTerminal,
  onCreateMarkdown,
  onCreateCode,
  onCreateImage,
  onOpenFilePicker,
  onSaveAll,
  onFitAll,
  onFollowPeer,
  onRequestHostShell,
  onKillAllLocalShells,
}: CommandPaletteProps) {
  const { t } = useI18n();
  const [query, setQuery] = useState(initialQuery);
  const [activeIdx, setActiveIdx] = useState(0);

  const commands = useMemo<PaletteCommand[]>(() => {
    const base: PaletteCommand[] = [
      {
        id: "new-term",
        label: t.cmdNewTerm,
        hint: ":new shell",
        category: t.catCreate,
        icon: <TerminalWindow size={15} className="text-teal-600 dark:text-teal-300" />,
        run: onCreateTerminal,
      },
      {
        id: "new-md",
        label: t.cmdNewMd,
        hint: ":new text",
        category: t.catCreate,
        icon: <FileText size={15} className="text-violet-600 dark:text-violet-300" />,
        run: onCreateMarkdown,
      },
      {
        id: "new-code",
        label: t.cmdNewCode,
        hint: "Rust / TS / Python",
        category: t.catCreate,
        icon: <Code size={15} className="text-sky-600 dark:text-sky-300" />,
        run: onCreateCode,
      },
      {
        id: "new-img",
        label: t.cmdNewImg,
        hint: t.cmdNewImgHint,
        category: t.catCreate,
        icon: <ImageIcon size={15} className="text-rose-600 dark:text-rose-300" />,
        run: onCreateImage,
      },
      {
        id: "open-local",
        label: t.cmdMountFile,
        hint: t.cmdMountHint,
        category: t.catLocalSync,
        icon: <FolderOpen size={15} className="text-slate-500 dark:text-slate-300" />,
        run: onOpenFilePicker,
      },
      {
        id: "save-all",
        label: t.cmdSaveAll,
        hint: `:save · ${MOD_PREFIX}S`,
        category: t.catLocalSync,
        icon: <FloppyDisk size={15} className="text-amber-600 dark:text-amber-300" />,
        run: onSaveAll,
      },
      {
        id: "fit-all",
        label: t.cmdFitAll,
        hint: ":goto 0 0 · 0",
        category: t.catCanvas,
        icon: <ArrowsOutSimple size={15} className="text-slate-500 dark:text-slate-300" />,
        run: onFitAll,
      },
      {
        id: "host-shell",
        label: t.cmdHostShell,
        hint: ":new shell @host",
        category: t.catP2pShell,
        icon: <TerminalWindow size={15} className="text-sky-600 dark:text-sky-300" />,
        run: onRequestHostShell,
      },
      {
        id: "kill-shells",
        label: t.cmdKillShells,
        hint: `:kill · ${MOD_PREFIX}Shift+K`,
        category: t.catSecurity,
        icon: <ShieldWarning size={15} className="text-rose-600 dark:text-rose-400" />,
        run: onKillAllLocalShells,
      },
    ];

    const peerCmds: PaletteCommand[] = peers.map((p) => ({
      id: `follow-${p.id}`,
      label: t.followPeer(p.name),
      hint: p.activity,
      category: t.catCollaborators,
      icon: <UsersThree size={15} style={{ color: p.color }} />,
      run: () => onFollowPeer(p.id),
    }));

    if (localRoom) return base.filter(cmd => cmd.id !== "host-shell" && cmd.id !== "save-all");
    return [...base, ...peerCmds];
  }, [
    t,
    peers,
    onCreateTerminal,
    onCreateMarkdown,
    onCreateCode,
    onCreateImage,
    onOpenFilePicker,
    onSaveAll,
    onFitAll,
    onFollowPeer,
    onRequestHostShell,
    onKillAllLocalShells,
  ]);

  const isTuiMode = query.trim().startsWith(":");

  const filtered = useMemo(() => {
    const q = query.trim().replace(/^:/, "").toLowerCase();
    if (!q) return commands;
    return commands.filter(
      (c) =>
        c.label.toLowerCase().includes(q) ||
        c.category.toLowerCase().includes(q) ||
        (c.hint?.toLowerCase().includes(q) ?? false)
    );
  }, [commands, query]);

  useEffect(() => {
    if (open) {
      setQuery(initialQuery);
      setActiveIdx(0);
    }
  }, [open, initialQuery]);

  if (!open) return null;

  const executeSelected = () => {
    if (isTuiMode && onExecuteTuiCommand(query.trim())) {
      onClose();
      return;
    }
    const cmd = filtered[activeIdx];
    if (!cmd) return;
    onClose();
    cmd.run();
  };

  return (
    <div
      onClick={onClose}
      className="fixed inset-0 z-50 flex items-start justify-center bg-black/40 pt-[14vh] backdrop-blur-xs dark:bg-black/55"
    >
      <div
        onClick={(e) => e.stopPropagation()}
        className="window-surface w-full max-w-lg overflow-hidden rounded-2xl"
      >
        <div className="flex items-center gap-2.5 border-b border-slate-900/10 px-4 py-3 dark:border-white/[0.08]">
          <MagnifyingGlass size={16} className="text-slate-400" />
          <input
            autoFocus
            value={query}
            onChange={(e) => {
              const next = e.target.value.replace(/^:{2,}/, ":");
              setQuery(next);
              setActiveIdx(0);
            }}
            onKeyDown={(e) => {
              if (e.key === "Escape") {
                onClose();
              } else if (e.key === "ArrowDown") {
                e.preventDefault();
                setActiveIdx((i) => Math.min(filtered.length - 1, i + 1));
              } else if (e.key === "ArrowUp") {
                e.preventDefault();
                setActiveIdx((i) => Math.max(0, i - 1));
              } else if (e.key === "Enter") {
                e.preventDefault();
                executeSelected();
              }
            }}
            placeholder={t.palettePlaceholder}
            className="w-full bg-transparent text-[13px] text-slate-900 placeholder-slate-400 outline-none dark:text-slate-100 dark:placeholder-slate-500"
          />
          <kbd className="font-mono-code rounded-full border border-slate-900/10 bg-slate-900/5 px-2 py-0.5 text-[10.5px] text-slate-500 dark:border-white/10 dark:bg-white/5 dark:text-slate-400">
            ESC
          </kbd>
        </div>

        {isTuiMode && (
          <div className="border-b border-teal-500/20 bg-teal-500/10 px-4 py-1.5 text-[11px] text-teal-800 dark:border-teal-400/20 dark:bg-teal-500/8 dark:text-teal-200">
            {t.tuiModePrefix} <kbd className="font-mono-code">Enter</kbd> {t.tuiModeRun}{" "}
            <code className="font-mono-code font-semibold">{query.trim()}</code>
          </div>
        )}

        <div
          data-allow-native-scroll="true"
          className="tcanvas-scroll max-h-80 overflow-y-auto p-1.5"
        >
          {filtered.length === 0 ? (
            <div className="px-4 py-6 text-center text-[12.5px] text-slate-500">
              {isTuiMode ? t.paletteEmptyTui : t.paletteEmpty}
            </div>
          ) : (
            filtered.map((cmd, idx) => (
              <button
                key={cmd.id}
                type="button"
                onMouseEnter={() => setActiveIdx(idx)}
                onClick={() => {
                  onClose();
                  cmd.run();
                }}
                className={`flex w-full cursor-pointer items-center justify-between rounded-xl px-3 py-2 text-left text-[12.5px] transition-colors ${
                  idx === activeIdx
                    ? "bg-slate-900/[0.07] text-slate-950 dark:bg-white/[0.09] dark:text-slate-50"
                    : "text-slate-700 hover:bg-slate-900/[0.04] dark:text-slate-300 dark:hover:bg-white/[0.05]"
                }`}
              >
                <div className="flex items-center gap-2.5">
                  {cmd.icon}
                  <span className="font-medium">{cmd.label}</span>
                </div>
                <div className="flex items-center gap-2">
                  {cmd.hint && (
                    <span className="font-mono-code text-[11px] text-slate-400 dark:text-slate-500">
                      {cmd.hint}
                    </span>
                  )}
                  <span className="rounded-full bg-slate-900/6 px-2 py-0.5 text-[10px] text-slate-500 dark:bg-white/[0.05] dark:text-slate-400">
                    {cmd.category}
                  </span>
                </div>
              </button>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
