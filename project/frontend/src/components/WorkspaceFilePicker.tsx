import { useEffect, useState } from "react";
import {
  ArrowLeft,
  Code,
  FileText,
  Folder,
  FolderOpen,
  Image as ImageIcon,
  MagnifyingGlass,
  X,
} from "@phosphor-icons/react";
import {
  classifyFileKind,
  listWorkspaceFiles,
  type WorkspaceFileEntry,
} from "../lib/bridge";

interface WorkspaceFilePickerProps {
  open: boolean;
  workspaceDir: string;
  onClose: () => void;
  onSelectWorkspaceFile: (relPath: string) => void;
  onPickOsFile: () => void;
}

export function WorkspaceFilePicker({
  open,
  workspaceDir,
  onClose,
  onSelectWorkspaceFile,
  onPickOsFile,
}: WorkspaceFilePickerProps) {
  const [currentDir, setCurrentDir] = useState("");
  const [entries, setEntries] = useState<WorkspaceFileEntry[]>([]);
  const [loading, setLoading] = useState(false);
  const [filter, setFilter] = useState("");

  useEffect(() => {
    if (!open) return;
    let cancelled = false;
    setLoading(true);
    void listWorkspaceFiles(currentDir).then((list) => {
      if (!cancelled) {
        setEntries(list);
        setLoading(false);
      }
    });
    return () => {
      cancelled = true;
    };
  }, [open, currentDir]);

  if (!open) return null;

  const filtered = entries.filter((e) =>
    e.name.toLowerCase().includes(filter.trim().toLowerCase())
  );

  const goUp = () => {
    const parts = currentDir.split("/").filter(Boolean);
    parts.pop();
    setCurrentDir(parts.join("/"));
  };

  return (
    <div
      onClick={onClose}
      className="fixed inset-0 z-50 flex items-start justify-center bg-black/60 pt-[12vh] backdrop-blur-sm"
    >
      <div
        onClick={(e) => e.stopPropagation()}
        className="window-surface flex w-full max-w-lg flex-col overflow-hidden rounded-2xl border-white/15"
      >
        <div className="flex items-center justify-between border-b border-white/[0.08] px-4 py-3">
          <div className="min-w-0">
            <div className="text-[13px] font-semibold text-slate-100">
              Mount Workspace File
            </div>
            <div className="font-mono-code truncate text-[11px] text-slate-400">
              {workspaceDir}
              {currentDir ? `/${currentDir}` : ""}
            </div>
          </div>
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => {
                onClose();
                onPickOsFile();
              }}
              className="inner-pill flex cursor-pointer items-center gap-1 px-2.5 text-[11px] text-slate-300 hover:text-slate-100"
            >
              <FolderOpen size={12} />
              <span>OS Dialog</span>
            </button>
            <button
              type="button"
              onClick={onClose}
              aria-label="Close file picker"
              className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-full text-slate-400 hover:bg-white/10 hover:text-slate-100"
            >
              <X size={13} />
            </button>
          </div>
        </div>

        <div className="flex items-center gap-2 border-b border-white/[0.06] px-4 py-2">
          {currentDir && (
            <button
              type="button"
              onClick={goUp}
              className="inner-pill flex cursor-pointer items-center gap-1 px-2 text-[11px] text-slate-300"
            >
              <ArrowLeft size={11} />
              <span>Up</span>
            </button>
          )}
          <MagnifyingGlass size={14} className="text-slate-500" />
          <input
            autoFocus
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            placeholder="Filter files in current folder..."
            className="w-full bg-transparent text-[12.5px] text-slate-100 placeholder-slate-500 outline-none"
          />
        </div>

        <div
          data-allow-native-scroll="true"
          className="tcanvas-scroll max-h-80 overflow-y-auto p-1.5"
        >
          {loading ? (
            <div className="py-8 text-center text-[12px] text-slate-500">
              Loading directory...
            </div>
          ) : filtered.length === 0 ? (
            <div className="py-8 text-center text-[12px] text-slate-500">
              No files found
            </div>
          ) : (
            filtered.map((entry) => {
              const kind = entry.is_dir ? null : classifyFileKind(entry.name);
              return (
                <button
                  key={entry.path}
                  type="button"
                  onClick={() => {
                    if (entry.is_dir) {
                      setFilter("");
                      setCurrentDir(entry.path);
                    } else {
                      onClose();
                      onSelectWorkspaceFile(entry.path);
                    }
                  }}
                  className="flex w-full cursor-pointer items-center justify-between rounded-xl px-3 py-2 text-left text-[12.5px] text-slate-200 transition-colors hover:bg-white/[0.08]"
                >
                  <div className="flex min-w-0 items-center gap-2.5">
                    {entry.is_dir ? (
                      <Folder size={15} weight="fill" className="shrink-0 text-amber-300/80" />
                    ) : kind === "markdown" ? (
                      <FileText size={15} className="shrink-0 text-violet-300" />
                    ) : kind === "image" ? (
                      <ImageIcon size={15} className="shrink-0 text-rose-300" />
                    ) : (
                      <Code size={15} className="shrink-0 text-sky-300" />
                    )}
                    <span className="font-mono-code truncate">{entry.name}</span>
                  </div>
                  <span className="font-mono-code shrink-0 text-[10.5px] text-slate-500">
                    {entry.is_dir
                      ? "dir"
                      : entry.size < 1024
                        ? `${entry.size} B`
                        : `${(entry.size / 1024).toFixed(1)} KB`}
                  </span>
                </button>
              );
            })
          )}
        </div>
      </div>
    </div>
  );
}
