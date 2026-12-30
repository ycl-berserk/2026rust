import { useEffect, useMemo, useRef, useState } from "react";
import { createDocument, EditorContent, useEditor } from "@tiptap/react";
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
import { Compartment, EditorState } from "@codemirror/state";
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
import { changedText, isLocalTextChange, remoteMarkdownTransaction, remoteTextTransaction } from "../../lib/editorSync";
import { useI18n } from "../../lib/i18n";
import { MOD_PREFIX } from "../../lib/platform";
import { computeSimpleDiff } from "../../lib/syntax";
import { useTheme } from "../../lib/theme";
import type { MarkdownPayload } from "../../types/workspace";
import { editorThemeExtensions } from "./CodeWidget";

interface MarkdownWidgetProps {
  data: MarkdownPayload;
  externalScroll?: { ratio: number; seq: number };
  onChangeContent: (next: string) => void;
  onFormatTables?: () => void;
  onSaveLocal: (forceSaveAs?: boolean) => void;
  onScrollChange: (ratio: number, topLine: number) => void;
}

export function MarkdownWidget({
  data,
  externalScroll,
  onChangeContent,
  onFormatTables,
  onSaveLocal,
  onScrollChange,
}: MarkdownWidgetProps) {
  const { t } = useI18n();
  const { theme } = useTheme();
  const themeRef = useRef(theme);
  themeRef.current = theme;
  const themeCompartmentRef = useRef(new Compartment());

  const [showDiff, setShowDiff] = useState(false);
  const renderScrollRef = useRef<HTMLDivElement | null>(null);
  const sourceHostRef = useRef<HTMLDivElement | null>(null);
  const sourceViewRef = useRef<EditorView | null>(null);
  const sourceTextRef = useRef("");
  const renderedMdRef = useRef<string>(data.viewMode === "source" ? "" : data.content);
  const suppressScrollUntilRef = useRef<number>(0);

  const onChangeRef = useRef(onChangeContent);
  onChangeRef.current = onChangeContent;
  const onFormatRef = useRef(onFormatTables);
  onFormatRef.current = onFormatTables;
  const onScrollRef = useRef(onScrollChange);
  onScrollRef.current = onScrollChange;

  const isSourceMode = data.viewMode === "source";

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
    content: isSourceMode ? "" : data.content,
    onUpdate({ editor: ed }) {
      const storage = ed.storage as { markdown?: { getMarkdown: () => string } };
      const md = storage.markdown?.getMarkdown() ?? ed.getText();
      renderedMdRef.current = md;
      onChangeRef.current(md);
    },
  });

  useEffect(() => {
    if (!editor || isSourceMode || showDiff) return;
    if (data.content === renderedMdRef.current) return;
    // Use tiptap-markdown's parser just as its setContent command does, then
    // map selection and history through only the changed ProseMirror range.
    const { parser } = editor.storage.markdown as { parser: { parse(source: string): string } };
    const next = createDocument(parser.parse(data.content), editor.schema);
    const tr = remoteMarkdownTransaction(editor.state, next);
    if (tr) editor.view.dispatch(tr);
    renderedMdRef.current = data.content;
  }, [editor, data.content, isSourceMode, showDiff]);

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
        themeCompartmentRef.current.of(editorThemeExtensions(themeRef.current)),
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
          if (!update.docChanged) return;
          sourceTextRef.current = changedText(sourceTextRef.current, update.changes);
          if (update.transactions.some(isLocalTextChange)) {
            onChangeRef.current(sourceTextRef.current);
          }
        }),
      ],
    });

    sourceTextRef.current = state.doc.toString();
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

  // Live-update CodeMirror theme in source mode
  useEffect(() => {
    const view = sourceViewRef.current;
    if (!view) return;
    view.dispatch({
      effects: themeCompartmentRef.current.reconfigure(editorThemeExtensions(theme)),
    });
  }, [theme]);

  useEffect(() => {
    if (!isSourceMode || !sourceViewRef.current) return;
    const view = sourceViewRef.current;
    const tr = remoteTextTransaction(view.state, data.content, sourceTextRef.current);
    if (tr) view.dispatch(tr);
  }, [data.content, isSourceMode]);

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
    () => showDiff ? computeSimpleDiff(data.file.savedSnapshot, data.content) : [],
    [showDiff, data.file.savedSnapshot, data.content]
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
        className="flex h-full flex-col bg-slate-50 dark:bg-[#0c0f16]/90"
      >
        <div className="flex items-center justify-between border-b border-slate-900/[0.08] px-3.5 py-2 text-[11.5px] dark:border-white/[0.07]">
          <div className="flex items-center gap-1.5 text-amber-700 dark:text-amber-300">
            <GitDiff size={13} />
            <span className="font-mono-code">
              {t.mdDiffTitle(data.file.path)}
            </span>
          </div>
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => setShowDiff(false)}
              className="inner-pill cursor-pointer px-2.5 text-[11px] text-slate-600 dark:text-slate-300"
            >
              {t.mdBack}
            </button>
            <button
              type="button"
              onClick={() => {
                onSaveLocal(false);
                setShowDiff(false);
              }}
              className="inner-pill flex cursor-pointer items-center gap-1 border-amber-500/50 bg-amber-500/15 px-2.5 text-[11px] font-medium text-amber-700 dark:border-amber-400/50 dark:text-amber-200"
            >
              <FloppyDisk size={12} />
              <span>{t.mdOverwriteLocal}</span>
            </button>
          </div>
        </div>

        <div className="tcanvas-scroll font-mono-code flex-1 overflow-y-auto px-3 py-2 text-[11.5px] leading-relaxed select-text">
          {diffLines.map((d, idx) => (
            <div
              key={idx}
              className={`rounded px-2 py-0.5 ${
                d.type === "added"
                  ? "bg-emerald-500/15 text-emerald-700 dark:text-emerald-300"
                  : d.type === "removed"
                    ? "bg-rose-500/15 text-rose-700 line-through dark:text-rose-300"
                    : "text-slate-500 dark:text-slate-400"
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
      {!isSourceMode && editor && (
        <div className="flex shrink-0 items-center justify-between border-b border-slate-900/[0.07] bg-slate-900/[0.015] px-2.5 py-1 text-slate-500 dark:border-white/[0.06] dark:bg-white/[0.015] dark:text-slate-400">
          <div className="flex items-center gap-0.5">
            <ToolbarBtn
              title={t.mdHeading}
              active={editor.isActive("heading")}
              onClick={() => editor.chain().focus().toggleHeading({ level: 2 }).run()}
              icon={<TextHOne size={13} />}
            />
            <ToolbarBtn
              title={t.mdBold}
              active={editor.isActive("bold")}
              onClick={() => editor.chain().focus().toggleBold().run()}
              icon={<TextB size={13} />}
            />
            <ToolbarBtn
              title={t.mdItalic}
              active={editor.isActive("italic")}
              onClick={() => editor.chain().focus().toggleItalic().run()}
              icon={<TextItalic size={13} />}
            />
            <ToolbarBtn
              title={t.mdInlineCode}
              active={editor.isActive("code")}
              onClick={() => editor.chain().focus().toggleCode().run()}
              icon={<CodeIcon size={13} />}
            />
            <ToolbarBtn
              title={t.mdBlockquote}
              active={editor.isActive("blockquote")}
              onClick={() => editor.chain().focus().toggleBlockquote().run()}
              icon={<Quotes size={13} />}
            />
            <ToolbarBtn
              title={t.mdTaskList}
              active={editor.isActive("taskList")}
              onClick={() => editor.chain().focus().toggleTaskList().run()}
              icon={<ListChecks size={13} />}
            />
            <ToolbarBtn
              title={t.mdInsertTable}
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
          <span className="font-mono-code text-[10px] text-slate-400 dark:text-slate-500">
            {t.mdClickToEdit}
          </span>
        </div>
      )}

      {isSourceMode && onFormatTables && (
        <div className="flex shrink-0 items-center justify-between border-b border-slate-900/[0.07] bg-slate-900/[0.015] px-3 py-1 text-[10.5px] text-slate-500 dark:border-white/[0.06] dark:bg-white/[0.015]">
          <span className="font-mono-code">{t.mdSourceLabel}</span>
          <button
            type="button"
            onClick={onFormatTables}
            className="font-mono-code cursor-pointer rounded-full px-2 py-0.5 text-slate-500 hover:bg-slate-900/6 hover:text-slate-800 dark:text-slate-400 dark:hover:bg-white/8 dark:hover:text-slate-200"
          >
            {t.mdAlignTables}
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
        <div className="flex items-center justify-between border-t border-slate-900/[0.07] bg-amber-500/[0.08] px-3.5 py-1.5 text-[11px] text-amber-800 dark:border-white/[0.06] dark:bg-amber-500/[0.05] dark:text-amber-200/90">
          <span className="truncate">
            {t.mdUnsaved}{" "}
            <code className="font-mono-code text-amber-900 dark:text-amber-200">
              {data.file.path}
            </code>
          </span>
          <div className="flex shrink-0 items-center gap-1.5">
            <button
              type="button"
              onClick={() => setShowDiff(true)}
              className="cursor-pointer rounded-full px-2 py-0.5 text-amber-700 hover:bg-amber-500/15 dark:text-amber-300/80 dark:hover:text-amber-200"
            >
              {t.mdDiff}
            </button>
            <button
              type="button"
              onClick={() => onSaveLocal(true)}
              className="cursor-pointer rounded-full px-2 py-0.5 text-slate-600 hover:bg-slate-900/6 dark:text-slate-300 dark:hover:bg-white/8"
            >
              {t.mdSaveCopy}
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
          ? "bg-violet-500/20 text-violet-700 dark:bg-violet-500/25 dark:text-violet-200"
          : "hover:bg-slate-900/8 hover:text-slate-900 dark:hover:bg-white/10 dark:hover:text-slate-100"
      }`}
    >
      {icon}
    </button>
  );
}

export function LocalSavePill({
  saveState,
  onSave,
}: {
  saveState: MarkdownPayload["file"]["saveState"];
  onSave: () => void;
}) {
  const { t } = useI18n();

  if (saveState === "modified") {
    return (
      <button
        type="button"
        onClick={onSave}
        title={t.saveShortcutTitle(MOD_PREFIX)}
        className="inner-pill flex cursor-pointer items-center gap-1.5 border-amber-500/45 bg-amber-500/15 px-2.5 text-[12.5px] font-medium text-amber-700 hover:bg-amber-500/25 dark:border-amber-400/45 dark:text-amber-200"
      >
        <span className="h-2 w-2 rounded-full bg-amber-500 shadow-[0_0_8px_#fbbf24] dark:bg-amber-400" />
        <span>{t.saveBtn(MOD_PREFIX)}</span>
      </button>
    );
  }

  if (saveState === "scratch" || saveState === "unverified") {
    return (
      <button
        type="button"
        onClick={onSave}
        title={saveState === "unverified" ? t.saveAsUnverifiedTitle : t.saveAsScratchTitle}
        className="inner-pill flex cursor-pointer items-center gap-1.5 px-2.5 text-[12.5px] font-medium text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-slate-100"
      >
        <FloppyDisk size={14} />
        <span>{saveState === "unverified" ? t.saveAsUnbound : t.saveAs}</span>
      </button>
    );
  }

  return (
    <span
      title={t.localSyncedTitle}
      className="inner-pill flex items-center gap-1.5 border-emerald-500/35 bg-emerald-500/12 px-2.5 text-[12.5px] font-medium text-emerald-700 dark:border-emerald-400/35 dark:text-emerald-300"
    >
      <Check size={14} weight="bold" />
      <span>{t.localSynced}</span>
    </span>
  );
}
