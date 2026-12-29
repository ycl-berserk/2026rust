import { useEffect, useRef } from "react";
import { FitAddon } from "@xterm/addon-fit";
import { Terminal, type ITheme } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { fetchPtyRawHistory } from "../../lib/bridge";
import { subscribePtyRawBytes } from "../../lib/ptyBus";
import { TerminalScreen } from "../../lib/terminalScreen";
import { useTheme, type ThemeMode } from "../../lib/theme";
import type { TerminalPayload } from "../../types/workspace";

const DARK_TERM_THEME: ITheme = {
  background: "#0b0e14",
  foreground: "#e2e8f0",
  cursor: "#2dd4bf",
  cursorAccent: "#090b10",
  selectionBackground: "rgba(45, 212, 191, 0.28)",
  black: "#1e293b",
  red: "#fb7185",
  green: "#22c55e",
  yellow: "#fbbf24",
  blue: "#60a5fa",
  magenta: "#c084fc",
  cyan: "#2dd4bf",
  white: "#e2e8f0",
  brightBlack: "#64748b",
  brightRed: "#fda4af",
  brightGreen: "#4ade80",
  brightYellow: "#fde68a",
  brightBlue: "#93c5fd",
  brightMagenta: "#d8b4fe",
  brightCyan: "#5eead4",
  brightWhite: "#f8fafc",
};

const LIGHT_TERM_THEME: ITheme = {
  background: "#fafbfc",
  foreground: "#1e293b",
  cursor: "#0d9488",
  cursorAccent: "#ffffff",
  selectionBackground: "rgba(13, 148, 136, 0.22)",
  black: "#1e293b",
  red: "#dc2626",
  green: "#15803d",
  yellow: "#b45309",
  blue: "#2563eb",
  magenta: "#7c3aed",
  cyan: "#0f766e",
  white: "#475569",
  brightBlack: "#64748b",
  brightRed: "#e11d48",
  brightGreen: "#16a34a",
  brightYellow: "#d97706",
  brightBlue: "#0284c7",
  brightMagenta: "#9333ea",
  brightCyan: "#0d9488",
  brightWhite: "#0f172a",
};

function termThemeFor(mode: ThemeMode): ITheme {
  return mode === "dark" ? DARK_TERM_THEME : LIGHT_TERM_THEME;
}

interface TerminalWidgetProps {
  widgetId: string;
  data: TerminalPayload;
  hostOs?: string;
  fontSize?: number;
  externalScroll?: { ratio: number; seq: number };
  onSendRawInput: (rawBytes: string) => void;
  onResizePty: (rows: number, cols: number) => void;
  onScrollChange: (ratio: number, topLine: number, isAtBottom: boolean) => void;
}

const MIN_PTY_ROWS = 4;
const MIN_PTY_COLS = 16;

export function TerminalWidget({
  widgetId,
  data,
  hostOs,
  fontSize = 15,
  externalScroll,
  onSendRawInput,
  onResizePty,
  onScrollChange,
}: TerminalWidgetProps) {
  const { theme } = useTheme();
  const themeRef = useRef(theme);
  themeRef.current = theme;
  const hostOsRef = useRef(hostOs);
  hostOsRef.current = hostOs;

  const hostRef = useRef<HTMLDivElement | null>(null);
  const termRef = useRef<Terminal | null>(null);
  const fitRef = useRef<FitAddon | null>(null);
  const lastSentSizeRef = useRef<{ rows: number; cols: number } | null>(null);
  const ptyResizeTimerRef = useRef<number | null>(null);
  const screenRef = useRef(data.lines);
  screenRef.current = data.lines;
  const renderFallbackRef = useRef<(() => void) | null>(null);
  const suppressScrollUntilRef = useRef<number>(0);

  const onSendRef = useRef(onSendRawInput);
  onSendRef.current = onSendRawInput;
  const onResizeRef = useRef(onResizePty);
  onResizeRef.current = onResizePty;
  const onScrollRef = useRef(onScrollChange);
  onScrollRef.current = onScrollChange;

  useEffect(() => {
    const container = hostRef.current;
    if (!container) return;

    const term = new Terminal({
      cursorBlink: true,
      cursorStyle: "bar",
      fontFamily:
        '"JetBrains Mono", "Cascadia Code", "Fira Code", ui-monospace, monospace',
      fontSize,
      lineHeight: 1.4,
      scrollback: 2000,
      minimumContrastRatio: 4.5,
      allowProposedApi: true,
      windowsPty:
        hostOsRef.current === "windows"
          ? { backend: "conpty", buildNumber: 22621 }
          : undefined,
      theme: termThemeFor(themeRef.current),
    });

    const fitAddon = new FitAddon();
    term.loadAddon(fitAddon);
    term.open(container);
    termRef.current = term;
    fitRef.current = fitAddon;
    lastSentSizeRef.current = null;

    let inKeyDown = false;
    let emittedInCurrentKeyDown: string | null = null;

    term.attachCustomKeyEventHandler((ev) => {
      if (ev.type === "keydown" && ev.key === "Escape" && ev.shiftKey) {
        term.blur();
        return false;
      }
      if ((ev.ctrlKey || ev.metaKey) && ["k", "s", "=", "+", "-", "0"].includes(ev.key.toLowerCase())) {
        return false;
      }
      if (ev.type === "keydown") {
        inKeyDown = true;
        emittedInCurrentKeyDown = null;
      } else if (ev.type === "keypress") {
        inKeyDown = false;
        if (emittedInCurrentKeyDown !== null) {
          emittedInCurrentKeyDown = null;
          return false;
        }
      } else if (ev.type === "keyup") {
        inKeyDown = false;
        emittedInCurrentKeyDown = null;
      }
      return true;
    });

    const dataDisp = term.onData((raw) => {
      if (inKeyDown) {
        emittedInCurrentKeyDown = raw;
      }
      onSendRef.current(raw);
    });

    const scrollDisp = term.onScroll(() => {
      if (performance.now() < suppressScrollUntilRef.current) return;
      const buf = term.buffer.active;
      const maxTop = Math.max(1, buf.baseY);
      const ratio = Math.max(0, Math.min(1, buf.viewportY / maxTop));
      const isAtBottom = buf.viewportY >= buf.baseY;
      onScrollRef.current(ratio, buf.viewportY + 1, isAtBottom);
    });

    let disposed = false;
    const decoder = new TextDecoder("utf-8", { fatal: false });

    const writeNormalized = (bytes: Uint8Array) => {
      const text = decoder.decode(bytes, { stream: true });
      const cleaned = text.replace(
        /\x1b\[(?:[01]{1,2};)?(?:34;42|30;42|42;34|42;30)m/g,
        "\x1b[1;36m"
      );
      term.write(cleaned);
    };

    const sessionId = data.session.session_id;
    let pending: Uint8Array[] | null = [];
    const fallback = new TerminalScreen();
    let receivedRaw = false;
    let wroteFallback = false;
    let fallbackFrame: number | null = null;
    const paintFallback = () => {
      fallbackFrame = null;
      if (disposed || pending || receivedRaw) return;
      const patch = fallback.update(screenRef.current, term.rows, term.cols);
      if (!patch) return;
      wroteFallback = true;
      term.write(patch);
    };
    const renderFallback = () => {
      if (disposed || pending || receivedRaw || fallbackFrame !== null) return;
      fallbackFrame = window.requestAnimationFrame(paintFallback);
    };
    renderFallbackRef.current = renderFallback;
    const resizeDisp = term.onResize(renderFallback);
    const writeRaw = (bytes: Uint8Array, replace = false) => {
      if ((replace && receivedRaw) || wroteFallback) {
        term.write("\x1bc");
        decoder.decode();
        wroteFallback = false;
      }
      receivedRaw = true;
      writeNormalized(bytes);
    };
    const unsubRaw = subscribePtyRawBytes(widgetId, (bytes, id, history) => {
      if (disposed || sessionId !== id || !bytes.length) return;
      if (history) {
        pending = null;
        writeRaw(bytes, true);
      } else if (pending) {
        pending.push(bytes);
      } else {
        writeRaw(bytes);
      }
    });

    const hydrate = (hist: Uint8Array | null) => {
      if (disposed || !pending) return;
      const chunks = pending;
      pending = null;
      if (hist?.length) writeRaw(hist, true);
      const buffered = new Uint8Array(chunks.reduce((size, chunk) => size + chunk.length, 0));
      let pos = 0;
      let skip = 0;
      for (const chunk of chunks) {
        buffered.set(chunk, pos);
        pos += chunk.length;
        if (hist && pos <= hist.length && buffered.subarray(0, pos).every(
          (byte, i) => byte === hist[hist.length - pos + i]
        )) skip = pos;
      }
      if (skip < buffered.length) writeRaw(buffered.subarray(skip));
      renderFallback();
    };
    const hydrationTimer = window.setTimeout(() => hydrate(null), 1500);
    // A discarded StrictMode mount or a history frame received on the SSE
    // stream already resolved this mount's request.
    queueMicrotask(() => {
      if (!disposed && pending) void fetchPtyRawHistory(widgetId, sessionId).then(hydrate);
    });

    let fitTimer: number | null = null;
    const schedulePtyResize = (rows: number, cols: number, immediate = false) => {
      const sendIfChanged = () => {
        if (disposed) return;
        const prev = lastSentSizeRef.current;
        if (prev && prev.rows === rows && prev.cols === cols) return;
        lastSentSizeRef.current = { rows, cols };
        onResizeRef.current(rows, cols);
      };
      if (ptyResizeTimerRef.current !== null) {
        window.clearTimeout(ptyResizeTimerRef.current);
        ptyResizeTimerRef.current = null;
      }
      if (immediate) {
        sendIfChanged();
      } else {
        ptyResizeTimerRef.current = window.setTimeout(sendIfChanged, 140);
      }
    };

    const doFit = (immediatePty = false) => {
      if (disposed) return;
      try {
        const dims = fitAddon.proposeDimensions();
        if (!dims || Number.isNaN(dims.rows) || Number.isNaN(dims.cols)) return;
        const nextCols = Math.max(MIN_PTY_COLS, dims.cols);
        const nextRows = Math.max(MIN_PTY_ROWS, dims.rows);
        if (term.cols !== nextCols || term.rows !== nextRows) {
          term.resize(nextCols, nextRows);
        }
        schedulePtyResize(term.rows, term.cols, immediatePty);
      } catch {
        // Container may be hidden during transition
      }
    };

    const initRaf = window.requestAnimationFrame(() => doFit(true));
    const observer = new ResizeObserver(() => {
      if (fitTimer !== null) window.clearTimeout(fitTimer);
      fitTimer = window.setTimeout(() => doFit(false), 50);
    });
    observer.observe(container);

    return () => {
      disposed = true;
      window.cancelAnimationFrame(initRaf);
      if (fallbackFrame !== null) window.cancelAnimationFrame(fallbackFrame);
      window.clearTimeout(hydrationTimer);
      if (fitTimer !== null) window.clearTimeout(fitTimer);
      if (ptyResizeTimerRef.current !== null) {
        window.clearTimeout(ptyResizeTimerRef.current);
        ptyResizeTimerRef.current = null;
      }
      observer.disconnect();
      unsubRaw();
      renderFallbackRef.current = null;
      resizeDisp.dispose();
      dataDisp.dispose();
      scrollDisp.dispose();
      term.dispose();
      termRef.current = null;
      fitRef.current = null;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [widgetId, data.session.session_id]);

  // Live-update xterm theme when user switches Light / Dark mode
  useEffect(() => {
    const term = termRef.current;
    if (!term) return;
    term.options.theme = termThemeFor(theme);
  }, [theme]);

  // Live-update xterm fontSize & refit without restarting the PTY session
  useEffect(() => {
    const term = termRef.current;
    const fitAddon = fitRef.current;
    if (!term || !fitAddon) return;
    if (term.options.fontSize !== fontSize) {
      term.options.fontSize = fontSize;
      try {
        const dims = fitAddon.proposeDimensions();
        if (dims && !Number.isNaN(dims.rows) && !Number.isNaN(dims.cols)) {
          const nextCols = Math.max(MIN_PTY_COLS, dims.cols);
          const nextRows = Math.max(MIN_PTY_ROWS, dims.rows);
          if (term.cols !== nextCols || term.rows !== nextRows) {
            term.resize(nextCols, nextRows);
          }
          const prev = lastSentSizeRef.current;
          if (!prev || prev.rows !== term.rows || prev.cols !== term.cols) {
            lastSentSizeRef.current = { rows: term.rows, cols: term.cols };
            onResizeRef.current(term.rows, term.cols);
          }
        }
      } catch {
        // Ignore fit error when hidden
      }
    }
  }, [fontSize]);

  // Fallback remote screen_lines sync
  useEffect(() => { renderFallbackRef.current?.(); }, [data.lines]);

  // Follow / jump-to-peer / Sync scroll override
  useEffect(() => {
    if (!externalScroll || !termRef.current) return;
    const term = termRef.current;
    const baseY = term.buffer.active.baseY;
    if (baseY <= 0) return;
    const targetLine = Math.round(baseY * externalScroll.ratio);
    if (Math.abs(term.buffer.active.viewportY - targetLine) < 1) return;
    suppressScrollUntilRef.current = performance.now() + 200;
    term.scrollToLine(targetLine);
  }, [externalScroll]);

  return (
    <div
      data-allow-native-scroll="true"
      onPointerDown={() => {
        window.requestAnimationFrame(() => termRef.current?.focus());
      }}
      onClick={() => termRef.current?.focus()}
      className="h-full w-full overflow-hidden bg-[#fafbfc] p-2.5 pr-4 dark:bg-[#0b0e14]"
    >
      <div ref={hostRef} className="h-full w-full" />
    </div>
  );
}
