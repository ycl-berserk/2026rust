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
  const [query, setQuery] = useState(initialQuery);
  const [activeIdx, setActiveIdx] = useState(0);

  const commands = useMemo<PaletteCommand[]>(() => {
    const base: PaletteCommand[] = [
      {
        id: "new-term",
        label: "New Local Terminal (PTY)",
        hint: ":new shell",
        category: "Create",
        icon: <TerminalWindow size={15} className="text-teal-300" />,
        run: onCreateTerminal,
      },
      {
        id: "new-md",
        label: "New Markdown Document",
        hint: ":new text",
        category: "Create",
        icon: <FileText size={15} className="text-violet-300" />,
        run: onCreateMarkdown,
      },
      {
        id: "new-code",
        label: "New Code File Card",
        hint: "Rust / TS / Python",
        category: "Create",
        icon: <Code size={15} className="text-sky-300" />,
        run: onCreateCode,
      },
      {
        id: "new-img",
        label: "Upload Image / Diagram",
        hint: "or paste ⌘V",
        category: "Create",
        icon: <ImageIcon size={15} className="text-rose-300" />,
        run: onCreateImage,
      },
      {
        id: "open-local",
        label: "Mount Workspace File onto Canvas...",
        hint: "Real disk sync",
        category: "Local Sync",
        icon: <FolderOpen size={15} className="text-slate-300" />,
        run: onOpenFilePicker,
      },
      {
        id: "save-all",
        label: "Save All Modified Files & Room Snapshot",
        hint: ":save · ⌘S",
        category: "Local Sync",
        icon: <FloppyDisk size={15} className="text-amber-300" />,
        run: onSaveAll,
      },
      {
        id: "fit-all",
        label: "Fit All Windows in Viewport",
        hint: ":goto 0 0 · 0",
        category: "Canvas",
        icon: <ArrowsOutSimple size={15} className="text-slate-300" />,
        run: onFitAll,
      },
      {
        id: "host-shell",
        label: "Request Remote @host Shared Shell",
        hint: ":new shell @host",
        category: "P2P Shell",
        icon: <TerminalWindow size={15} className="text-sky-300" />,
        run: onRequestHostShell,
      },
      {
        id: "kill-shells",
        label: "Emergency Kill All Local Shared Shells",
        hint: ":kill · Ctrl+Shift+K",
        category: "Security",
        icon: <ShieldWarning size={15} className="text-rose-400" />,
        run: onKillAllLocalShells,
      },
    ];

    const peerCmds: PaletteCommand[] = peers.map((p) => ({
      id: `follow-${p.id}`,
      label: `Follow ${p.name}`,
      hint: p.activity,
      category: "Collaborators",
      icon: <UsersThree size={15} style={{ color: p.color }} />,
      run: () => onFollowPeer(p.id),
    }));

    return [...base, ...peerCmds];
  }, [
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
      className="fixed inset-0 z-50 flex items-start justify-center bg-black/55 pt-[14vh] backdrop-blur-sm"
    >
      <div
        onClick={(e) => e.stopPropagation()}
        className="window-surface w-full max-w-lg overflow-hidden rounded-2xl border-white/15"
      >
        <div className="flex items-center gap-2.5 border-b border-white/[0.08] px-4 py-3">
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
            placeholder="Command palette or TUI command (:new shell, :new text, :goto 0 0, :save)..."
            className="w-full bg-transparent text-[13px] text-slate-100 placeholder-slate-500 outline-none"
          />
          <kbd className="font-mono-code rounded-full border border-white/10 bg-white/5 px-2 py-0.5 text-[10.5px] text-slate-400">
            ESC
          </kbd>
        </div>

        {isTuiMode && (
          <div className="border-b border-teal-400/20 bg-teal-500/8 px-4 py-1.5 text-[11px] text-teal-200">
            TUI Command Mode · Press <kbd className="font-mono-code">Enter</kbd> to run{" "}
            <code className="font-mono-code text-teal-100">{query.trim()}</code>
          </div>
        )}

        <div
          data-allow-native-scroll="true"
          className="tcanvas-scroll max-h-80 overflow-y-auto p-1.5"
        >
          {filtered.length === 0 ? (
            <div className="px-4 py-6 text-center text-[12.5px] text-slate-500">
              {isTuiMode
                ? "Press Enter to execute TUI command"
                : "No matching commands"}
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
                    ? "bg-white/[0.09] text-slate-50"
                    : "text-slate-300 hover:bg-white/[0.05]"
                }`}
              >
                <div className="flex items-center gap-2.5">
                  {cmd.icon}
                  <span className="font-medium">{cmd.label}</span>
                </div>
                <div className="flex items-center gap-2">
                  {cmd.hint && (
                    <span className="font-mono-code text-[11px] text-slate-500">
                      {cmd.hint}
                    </span>
                  )}
                  <span className="rounded-full bg-white/[0.05] px-2 py-0.5 text-[10px] text-slate-400">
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
