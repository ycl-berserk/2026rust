import { useEffect, useMemo, useRef, useState } from "react";
import { EditorContent, useEditor } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import TaskList from "@tiptap/extension-task-list";
import TaskItem from "@tiptap/extension-task-item";
import Table from "@tiptap/extension-table";
import TableRow from "@tiptap/extension-table-row";
import TableHeader from "@tiptap/extension-table-header";
import TableCell from "@tiptap/extension-table-cell";
import Link from "@tiptap/extension-link";
import { Markdown } from "tiptap-markdown";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { markdown as cmMarkdown } from "@codemirror/lang-markdown";
import { syntaxHighlighting } from "@codemirror/language";
import { EditorState } from "@codemirror/state";
import { EditorView, highlightActiveLine, keymap, lineNumbers } from "@codemirror/view";
import {
  Check,
  Code as CodeIcon,
  FloppyDisk,
  GitDiff,
  ListChecks,
  Quotes,
  Table as TableIcon,
  TextB,
  TextHOne,
  TextItalic,
} from "@phosphor-icons/react";
import { MOD_PREFIX } from "../../lib/platform";
import { computeSimpleDiff } from "../../lib/syntax";
import type { MarkdownPayload } from "../../types/workspace";
import { obsidianEditorTheme, obsidianHighlight } from "./CodeWidget";

interface MarkdownWidgetProps {
  data: MarkdownPayload;
  externalScroll?: { ratio: number; seq: number };
  onChangeContent: (next: string) => void;
  onFormatTables?: () => void;
  onSaveLocal: (forceSaveAs?: boolean) => void;
  onScrollChange: (ratio: number, topLine: number) => void;
}

/**
 * Two-mode collaborative Markdown editor (matching Typora / Notion / Obsidian UX):
 * 1) `render` (default): WYSIWYG rich Markdown — click directly anywhere in rendered headings,
 *    tables, blockquotes, lists, or code blocks to edit inline!
 * 2) `source`: Live syntax-highlighted Markdown source editor powered by CodeMirror 6 + `Ctrl+F` table alignment.
 */
export function MarkdownWidget({
  data,
  externalScroll,
  onChangeContent,
  onFormatTables,
  onSaveLocal,
  onScrollChange,
}: MarkdownWidgetProps) {
  const [showDiff, setShowDiff] = useState(false);
  const renderScrollRef = useRef<HTMLDivElement | null>(null);
  const sourceHostRef = useRef<HTMLDivElement | null>(null);
  const sourceViewRef = useRef<EditorView | null>(null);
  const lastEmittedMdRef = useRef<string>(data.content);
  const suppressScrollUntilRef = useRef<number>(0);

  const onChangeRef = useRef(onChangeContent);
  onChangeRef.current = onChangeContent;
  const onFormatRef = useRef(onFormatTables);
  onFormatRef.current = onFormatTables;
  const onScrollRef = useRef(onScrollChange);
  onScrollRef.current = onScrollChange;

  const isSourceMode = data.viewMode === "source";

  // 1. TipTap WYSIWYG Editor for `render` mode
  const editor = useEditor({
    extensions: [
      StarterKit.configure({
        heading: { levels: [1, 2, 3, 4, 5, 6] },
      }),
      TaskList,
      TaskItem.configure({ nested: true }),
      Table.configure({ resizable: false }),
      TableRow,
      TableHeader,
      TableCell,
      Link.configure({
        openOnClick: false,
        autolink: true,
      }),
      Markdown.configure({
        html: false,
        tightLists: true,
        transformPastedText: true,
        transformCopiedText: true,
      }),
    ],
    content: data.content,
    onUpdate({ editor: ed }) {
      const storage = ed.storage as { markdown?: { getMarkdown: () => string } };
      const md = storage.markdown?.getMarkdown() ?? ed.getText();
      lastEmittedMdRef.current = md;
      onChangeRef.current(md);
    },
  });

  // Sync external / source edits into TipTap when returning to Render mode or receiving remote CRDT edits
  useEffect(() => {
    if (!editor || isSourceMode) return;
    if (data.content === lastEmittedMdRef.current) return;
    lastEmittedMdRef.current = data.content;
    editor.commands.setContent(data.content, false);
  }, [editor, data.content, isSourceMode]);

  // 2. CodeMirror 6 Source Editor for `source` mode
  useEffect(() => {
    if (!isSourceMode || showDiff) return;
    const host = sourceHostRef.current;
    if (!host) return;

    const state = EditorState.create({
      doc: data.content,
      extensions: [
        lineNumbers(),
        history(),
        highlightActiveLine(),
        cmMarkdown(),
        syntaxHighlighting(obsidianHighlight),
        obsidianEditorTheme,
        keymap.of([
          indentWithTab,
          {
            key: "Ctrl-f",
            run: () => {
              onFormatRef.current?.();
              return true;
            },
          },
          ...defaultKeymap,
          ...historyKeymap,
        ]),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            const next = update.state.doc.toString();
            lastEmittedMdRef.current = next;
            onChangeRef.current(next);
          }
        }),
      ],
    });

    const view = new EditorView({ state, parent: host });
    sourceViewRef.current = view;

    const scroller = view.scrollDOM;
    scroller.setAttribute("data-allow-native-scroll", "true");
    scroller.classList.add("tcanvas-scroll");

    const onScroll = () => {
      if (performance.now() < suppressScrollUntilRef.current) return;
      const maxScroll = Math.max(1, scroller.scrollHeight - scroller.clientHeight);
      onScrollRef.current(
        scroller.scrollTop / maxScroll,
        Math.max(1, Math.round(scroller.scrollTop / 21) + 1)
      );
    };
    scroller.addEventListener("scroll", onScroll, { passive: true });

    return () => {
      scroller.removeEventListener("scroll", onScroll);
      view.destroy();
      sourceViewRef.current = null;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [isSourceMode, showDiff]);

  // Keep CodeMirror source doc synced with external CRDT updates or Ctrl+F table formatting
  useEffect(() => {
    if (!isSourceMode || !sourceViewRef.current) return;
    const view = sourceViewRef.current;
    const cur = view.state.doc.toString();
    if (cur !== data.content) {
      view.dispatch({ changes: { from: 0, to: cur.length, insert: data.content } });
    }
  }, [data.content, isSourceMode]);

  // External scroll sync (direct assignment + echo suppression prevents ping-pong wobble!)
  useEffect(() => {
    if (!externalScroll) return;
    const el = isSourceMode ? sourceViewRef.current?.scrollDOM : renderScrollRef.current;
    if (!el) return;
    const maxScroll = Math.max(0, el.scrollHeight - el.clientHeight);
    const targetTop = Math.round(maxScroll * externalScroll.ratio);
    if (Math.abs(el.scrollTop - targetTop) < 2) return;
    suppressScrollUntilRef.current = performance.now() + 200;
    el.scrollTop = targetTop;
  }, [externalScroll, isSourceMode]);

  const diffLines = useMemo(
    () => computeSimpleDiff(data.file.savedSnapshot, data.content),
    [data.file.savedSnapshot, data.content]
  );

  const handleRenderScroll = () => {
    if (performance.now() < suppressScrollUntilRef.current) return;
    const el = renderScrollRef.current;
    if (!el) return;
    const maxScroll = Math.max(1, el.scrollHeight - el.clientHeight);
    onScrollChange(
      el.scrollTop / maxScroll,
      Math.max(1, Math.round(el.scrollTop / 24) + 1)
    );
  };

  if (showDiff) {
    return (
      <div
        data-allow-native-scroll="true"
        className="flex h-full flex-col bg-[#0c0f16]/90"
      >
        <div className="flex items-center justify-between border-b border-white/[0.07] px-3.5 py-2 text-[11.5px]">
          <div className="flex items-center gap-1.5 text-amber-300">
            <GitDiff size={13} />
            <span className="font-mono-code">
              Diff before overwriting {data.file.path}
            </span>
          </div>
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => setShowDiff(false)}
              className="inner-pill cursor-pointer px-2.5 text-[11px] text-slate-300"
            >
              Back
            </button>
            <button
              type="button"
              onClick={() => {
                onSaveLocal(false);
                setShowDiff(false);
              }}
              className="inner-pill flex cursor-pointer items-center gap-1 border-amber-400/50 bg-amber-500/15 px-2.5 text-[11px] font-medium text-amber-200"
            >
              <FloppyDisk size={12} />
              <span>Overwrite Local</span>
            </button>
          </div>
        </div>

        <div className="tcanvas-scroll font-mono-code flex-1 overflow-y-auto px-3 py-2 text-[11.5px] leading-relaxed select-text">
          {diffLines.map((d, idx) => (
            <div
              key={idx}
              className={`rounded px-2 py-0.5 ${
                d.type === "added"
                  ? "bg-emerald-500/15 text-emerald-300"
                  : d.type === "removed"
                    ? "bg-rose-500/15 text-rose-300 line-through"
                    : "text-slate-400"
              }`}
            >
              <span className="mr-2 inline-block w-3 opacity-70">
                {d.type === "added" ? "+" : d.type === "removed" ? "-" : " "}
              </span>
              {d.text || " "}
            </div>
          ))}
        </div>
      </div>
    );
  }

  return (
    <div className="relative flex h-full w-full flex-col">
      {/* Compact Formatting Bar for Render WYSIWYG Mode */}
      {!isSourceMode && editor && (
        <div className="flex shrink-0 items-center justify-between border-b border-white/[0.06] bg-white/[0.015] px-2.5 py-1 text-slate-400">
          <div className="flex items-center gap-0.5">
            <ToolbarBtn
              title="Heading"
              active={editor.isActive("heading")}
              onClick={() => editor.chain().focus().toggleHeading({ level: 2 }).run()}
              icon={<TextHOne size={13} />}
            />
            <ToolbarBtn
              title="Bold (Ctrl+B)"
              active={editor.isActive("bold")}
              onClick={() => editor.chain().focus().toggleBold().run()}
              icon={<TextB size={13} />}
            />
            <ToolbarBtn
              title="Italic (Ctrl+I)"
              active={editor.isActive("italic")}
              onClick={() => editor.chain().focus().toggleItalic().run()}
              icon={<TextItalic size={13} />}
            />
            <ToolbarBtn
              title="Inline Code"
              active={editor.isActive("code")}
              onClick={() => editor.chain().focus().toggleCode().run()}
              icon={<CodeIcon size={13} />}
            />
            <ToolbarBtn
              title="Blockquote"
              active={editor.isActive("blockquote")}
              onClick={() => editor.chain().focus().toggleBlockquote().run()}
              icon={<Quotes size={13} />}
            />
            <ToolbarBtn
              title="Task Checklist"
              active={editor.isActive("taskList")}
              onClick={() => editor.chain().focus().toggleTaskList().run()}
              icon={<ListChecks size={13} />}
            />
            <ToolbarBtn
              title="Insert Table"
              active={editor.isActive("table")}
              onClick={() =>
                editor
                  .chain()
                  .focus()
                  .insertTable({ rows: 3, cols: 3, withHeaderRow: true })
                  .run()
              }
              icon={<TableIcon size={13} />}
            />
          </div>
          <span className="font-mono-code text-[10px] text-slate-500">
            Click directly to edit
          </span>
        </div>
      )}

      {/* Source Mode Toolbar */}
      {isSourceMode && onFormatTables && (
        <div className="flex shrink-0 items-center justify-between border-b border-white/[0.06] bg-white/[0.015] px-3 py-1 text-[10.5px] text-slate-500">
          <span className="font-mono-code">Markdown Source (CodeMirror)</span>
          <button
            type="button"
            onClick={onFormatTables}
            className="font-mono-code cursor-pointer rounded-full px-2 py-0.5 text-slate-400 hover:bg-white/8 hover:text-slate-200"
          >
            Align Tables · ^F
          </button>
        </div>
      )}

      {isSourceMode ? (
        <div
          data-allow-native-scroll="true"
          className="min-h-0 flex-1 overflow-hidden select-text"
        >
          <div ref={sourceHostRef} className="h-full w-full" />
        </div>
      ) : (
        <div
          ref={renderScrollRef}
          onScroll={handleRenderScroll}
          data-allow-native-scroll="true"
          onClick={() => editor?.commands.focus()}
          className="tcanvas-scroll tcanvas-prose min-h-0 flex-1 cursor-text overflow-y-auto px-5 py-4 pr-7 select-text"
        >
          <EditorContent editor={editor} />
        </div>
      )}

      {data.file.saveState === "modified" && (
        <div className="flex items-center justify-between border-t border-white/[0.06] bg-amber-500/[0.05] px-3.5 py-1.5 text-[11px] text-amber-200/90">
          <span className="truncate">
            Unsaved edits · bound to{" "}
            <code className="font-mono-code text-amber-200">
              {data.file.path}
            </code>
          </span>
          <div className="flex shrink-0 items-center gap-1.5">
            <button
              type="button"
              onClick={() => setShowDiff(true)}
              className="cursor-pointer rounded-full px-2 py-0.5 text-amber-300/80 hover:bg-amber-400/15 hover:text-amber-200"
            >
              Diff
            </button>
            <button
              type="button"
              onClick={() => onSaveLocal(true)}
              className="cursor-pointer rounded-full px-2 py-0.5 text-slate-300 hover:bg-white/8"
            >
              Save Copy
            </button>
          </div>
        </div>
      )}
    </div>
  );
}

function ToolbarBtn({
  title,
  active,
  icon,
  onClick,
}: {
  title: string;
  active?: boolean;
  icon: React.ReactNode;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      title={title}
      onClick={onClick}
      className={`flex h-6 w-6 cursor-pointer items-center justify-center rounded-md transition-colors ${
        active
          ? "bg-violet-500/25 text-violet-200"
          : "hover:bg-white/10 hover:text-slate-100"
      }`}
    >
      {icon}
    </button>
  );
}

/** Shared status pill rendered in Markdown/Code window headers */
export function LocalSavePill({
  saveState,
  onSave,
}: {
  saveState: MarkdownPayload["file"]["saveState"];
  onSave: () => void;
}) {
  if (saveState === "modified") {
    return (
      <button
        type="button"
        onClick={onSave}
        title={`Save changes back to local file (${MOD_PREFIX}S)`}
        className="inner-pill flex cursor-pointer items-center gap-1.5 border-amber-400/45 bg-amber-500/15 px-2.5 text-[11px] font-medium text-amber-200 hover:bg-amber-500/25"
      >
        <span className="h-1.5 w-1.5 rounded-full bg-amber-400 shadow-[0_0_8px_#fbbf24]" />
        <span>Save {MOD_PREFIX}S</span>
      </button>
    );
  }

  if (saveState === "scratch") {
    return (
      <button
        type="button"
        onClick={onSave}
        title="Save scratchpad to local disk"
        className="inner-pill flex cursor-pointer items-center gap-1 px-2 text-[11px] font-medium text-slate-300 hover:text-slate-100"
      >
        <FloppyDisk size={11} />
        <span>Save Local</span>
      </button>
    );
  }

  return (
    <span
      title="Synced with local disk"
      className="inner-pill flex items-center gap-1 border-emerald-400/35 bg-emerald-500/12 px-2.5 text-[11px] font-medium text-emerald-300"
    >
      <Check size={11} weight="bold" />
      <span>Local Synced</span>
    </span>
  );
}
