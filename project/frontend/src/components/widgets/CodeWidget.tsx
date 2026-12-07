import { useEffect, useRef } from "react";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { json } from "@codemirror/lang-json";
import { javascript } from "@codemirror/lang-javascript";
import { markdown } from "@codemirror/lang-markdown";
import { python } from "@codemirror/lang-python";
import { rust } from "@codemirror/lang-rust";
import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import { EditorState, RangeSetBuilder, StateEffect, StateField } from "@codemirror/state";
import {
  Decoration,
  type DecorationSet,
  EditorView,
  highlightActiveLine,
  keymap,
  lineNumbers,
} from "@codemirror/view";
import { tags as t } from "@lezer/highlight";
import type { CodePayload } from "../../types/workspace";

interface CodeWidgetProps {
  data: CodePayload;
  externalScroll?: { ratio: number; seq: number };
  onChangeContent: (next: string) => void;
  onPinRange: (range: [number, number] | null) => void;
  onScrollChange: (ratio: number, topLine: number) => void;
}

const setPinnedRangeEffect = StateEffect.define<[number, number] | null>();

const pinnedLineDeco = Decoration.line({ class: "cm-pinned-line" });

const pinnedRangeField = StateField.define<DecorationSet>({
  create() {
    return Decoration.none;
  },
  update(decos, tr) {
    for (const eff of tr.effects) {
      if (eff.is(setPinnedRangeEffect)) {
        const range = eff.value;
        if (!range) return Decoration.none;
        const builder = new RangeSetBuilder<Decoration>();
        const total = tr.state.doc.lines;
        const start = Math.max(1, Math.min(total, range[0]));
        const end = Math.max(start, Math.min(total, range[1]));
        for (let ln = start; ln <= end; ln++) {
          const line = tr.state.doc.line(ln);
          builder.add(line.from, line.from, pinnedLineDeco);
        }
        return builder.finish();
      }
    }
    return decos.map(tr.changes);
  },
  provide: (f) => EditorView.decorations.from(f),
});

export const obsidianHighlight = HighlightStyle.define([
  { tag: [t.keyword, t.controlKeyword, t.operatorKeyword, t.definitionKeyword], color: "#fb7185" },
  { tag: [t.typeName, t.className, t.namespace], color: "#38bdf8" },
  { tag: [t.function(t.variableName), t.function(t.propertyName)], color: "#fbbf24" },
  { tag: [t.string, t.special(t.string), t.regexp], color: "#34d399" },
  { tag: [t.number, t.bool, t.atom], color: "#c084fc" },
  { tag: [t.comment, t.lineComment, t.blockComment], color: "#64748b", fontStyle: "italic" },
  { tag: [t.macroName, t.meta], color: "#2dd4bf" },
  { tag: [t.propertyName, t.attributeName], color: "#93c5fd" },
  { tag: [t.heading], color: "#f8fafc", fontWeight: "600" },
  { tag: [t.strong], fontWeight: "700", color: "#f1f5f9" },
  { tag: [t.emphasis], fontStyle: "italic", color: "#cbd5e1" },
  { tag: [t.link, t.url], color: "#38bdf8", textDecoration: "underline" },
  { tag: [t.punctuation, t.bracket, t.operator], color: "#94a3b8" },
]);

export const obsidianEditorTheme = EditorView.theme(
  {
    "&": {
      height: "100%",
      backgroundColor: "rgba(11, 14, 21, 0.82)",
      color: "#e2e8f0",
      fontSize: "var(--tcanvas-code-size, 14.5px)",
      fontFamily:
        '"JetBrains Mono", "Cascadia Code", "Fira Code", ui-monospace, monospace',
    },
    ".cm-scroller": {
      overflow: "auto",
      lineHeight: "1.65",
      fontFamily: "inherit",
    },
    ".cm-content": {
      padding: "12px 28px 16px 6px",
      caretColor: "#2dd4bf",
    },
    ".cm-gutters": {
      backgroundColor: "rgba(11, 14, 21, 0.92)",
      color: "#475569",
      borderRight: "1px solid rgba(255, 255, 255, 0.05)",
      paddingRight: "4px",
      userSelect: "none",
    },
    ".cm-lineNumbers .cm-gutterElement": {
      padding: "0 10px 0 12px",
      cursor: "pointer",
      fontSize: "0.86em",
    },
    ".cm-lineNumbers .cm-gutterElement:hover": {
      color: "#e2e8f0",
    },
    ".cm-activeLine": {
      backgroundColor: "rgba(255, 255, 255, 0.03)",
    },
    ".cm-activeLineGutter": {
      backgroundColor: "rgba(255, 255, 255, 0.04)",
      color: "#94a3b8",
    },
    ".cm-selectionBackground, ::selection": {
      backgroundColor: "rgba(56, 189, 248, 0.25) !important",
    },
    "&.cm-focused .cm-cursor": {
      borderLeftColor: "#2dd4bf",
      borderLeftWidth: "1.5px",
    },
    "&.cm-focused": {
      outline: "none",
    },
    ".cm-pinned-line": {
      backgroundColor: "rgba(245, 158, 11, 0.14) !important",
      boxShadow: "inset 2px 0 0 0 #fbbf24",
    },
  },
  { dark: true }
);

export function languageExtensionFor(lang: string) {
  const lower = lang.toLowerCase();
  if (lower.includes("rust") || lower === "rs") return rust();
  if (lower.includes("typescript") || lower === "tsx" || lower === "ts") {
    return javascript({ typescript: true, jsx: lower.includes("x") });
  }
  if (lower.includes("javascript") || lower === "jsx" || lower === "js") {
    return javascript({ jsx: lower.includes("x") });
  }
  if (lower.includes("python") || lower === "py") return python();
  if (lower.includes("json")) return json();
  if (lower.includes("markdown") || lower === "md") return markdown();
  return [];
}

/**
 * Direct-editable syntax-highlighted code editor powered by CodeMirror 6:
 * - Edit directly on the highlighted code (zero mode switching!)
 * - Click line numbers in the gutter to pin/highlight lines for teammates (`Shift+Click` extends range)
 */
export function CodeWidget({
  data,
  externalScroll,
  onChangeContent,
  onPinRange,
  onScrollChange,
}: CodeWidgetProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const viewRef = useRef<EditorView | null>(null);
  const suppressScrollUntilRef = useRef<number>(0);
  const onChangeRef = useRef(onChangeContent);
  onChangeRef.current = onChangeContent;
  const onPinRef = useRef(onPinRange);
  onPinRef.current = onPinRange;
  const onScrollRef = useRef(onScrollChange);
  onScrollRef.current = onScrollChange;
  const pinnedRef = useRef(data.pinnedRange);
  pinnedRef.current = data.pinnedRange;

  useEffect(() => {
    const host = containerRef.current;
    if (!host) return;

    const state = EditorState.create({
      doc: data.content,
      extensions: [
        lineNumbers({
          domEventHandlers: {
            mousedown(view, line, event) {
              const ev = event as MouseEvent;
              const lineNo = view.state.doc.lineAt(line.from).number;
              const cur = pinnedRef.current;
              if (ev.shiftKey && cur) {
                onPinRef.current([
                  Math.min(cur[0], lineNo),
                  Math.max(cur[1], lineNo),
                ]);
              } else if (cur && cur[0] === lineNo && cur[1] === lineNo) {
                onPinRef.current(null);
              } else {
                onPinRef.current([
                  lineNo,
                  Math.min(lineNo + 2, view.state.doc.lines),
                ]);
              }
              return true;
            },
          },
        }),
        history(),
        highlightActiveLine(),
        pinnedRangeField,
        languageExtensionFor(data.language),
        syntaxHighlighting(obsidianHighlight),
        obsidianEditorTheme,
        keymap.of([indentWithTab, ...defaultKeymap, ...historyKeymap]),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            onChangeRef.current(update.state.doc.toString());
          }
        }),
      ],
    });

    const view = new EditorView({ state, parent: host });
    viewRef.current = view;

    if (data.pinnedRange) {
      view.dispatch({ effects: setPinnedRangeEffect.of(data.pinnedRange) });
    }

    const scroller = view.scrollDOM;
    scroller.setAttribute("data-allow-native-scroll", "true");
    scroller.classList.add("tcanvas-scroll");

    const onScroll = () => {
      if (performance.now() < suppressScrollUntilRef.current) return;
      const maxScroll = Math.max(1, scroller.scrollHeight - scroller.clientHeight);
      const ratio = scroller.scrollTop / maxScroll;
      const topLine = Math.max(1, Math.round(scroller.scrollTop / 21) + 1);
      onScrollRef.current(ratio, topLine);
    };
    scroller.addEventListener("scroll", onScroll, { passive: true });

    return () => {
      scroller.removeEventListener("scroll", onScroll);
      view.destroy();
      viewRef.current = null;
    };
    // Recreate editor only when language changes
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [data.language]);

  // Sync incoming remote CRDT content updates without clobbering active typing
  useEffect(() => {
    const view = viewRef.current;
    if (!view) return;
    const current = view.state.doc.toString();
    if (current !== data.content) {
      view.dispatch({
        changes: { from: 0, to: current.length, insert: data.content },
      });
    }
  }, [data.content]);

  // Sync pinned line decorations
  useEffect(() => {
    const view = viewRef.current;
    if (!view) return;
    view.dispatch({ effects: setPinnedRangeEffect.of(data.pinnedRange) });
  }, [data.pinnedRange]);

  // External scroll sync (direct assignment + echo suppression prevents ping-pong wobble!)
  useEffect(() => {
    const view = viewRef.current;
    if (!externalScroll || !view) return;
    const scroller = view.scrollDOM;
    const maxScroll = Math.max(0, scroller.scrollHeight - scroller.clientHeight);
    const targetTop = Math.round(maxScroll * externalScroll.ratio);
    if (Math.abs(scroller.scrollTop - targetTop) < 2) return;
    suppressScrollUntilRef.current = performance.now() + 200;
    scroller.scrollTop = targetTop;
  }, [externalScroll]);

  return (
    <div
      data-allow-native-scroll="true"
      className="h-full w-full overflow-hidden select-text"
    >
      <div ref={containerRef} className="h-full w-full" />
    </div>
  );
}
