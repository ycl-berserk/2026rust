import { useEffect, useRef } from "react";
import { FitAddon } from "@xterm/addon-fit";
import { Terminal } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { fetchPtyRawHistory } from "../../lib/bridge";
import { subscribePtyRawBytes } from "../../lib/ptyBus";
import type { TerminalPayload } from "../../types/workspace";

interface TerminalWidgetProps {
  widgetId: string;
  data: TerminalPayload;
  fontSize?: number;
  externalScroll?: { ratio: number; seq: number };
  onSendRawInput: (rawBytes: string) => void;
  onResizePty: (rows: number, cols: number) => void;
  onScrollChange: (ratio: number, topLine: number, isAtBottom: boolean) => void;
}

/**
 * Native local-grade interactive terminal powered by `@xterm/xterm` + `@xterm/addon-fit`:
 * - Streams raw ANSI/TrueColor bytes directly from `tcanvas-pty` (zero React render overhead)
 * - Full support for `vim`, `nano`, `less`, `htop`, `git diff`, `Ctrl+C`, `Ctrl+R`, `Tab`, mouse copy
 * - Automatically fits rows/cols on canvas window resize and syncs scroll presence
 */
export function TerminalWidget({
  widgetId,
  data,
  fontSize = 15,
  externalScroll,
  onSendRawInput,
  onResizePty,
  onScrollChange,
}: TerminalWidgetProps) {
  const hostRef = useRef<HTMLDivElement | null>(null);
  const termRef = useRef<Terminal | null>(null);
  const fitRef = useRef<FitAddon | null>(null);
  const receivedRawRef = useRef<boolean>(false);
  const wroteFallbackRef = useRef<boolean>(false);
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
      theme: {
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
      },
    });

    const fitAddon = new FitAddon();
    term.loadAddon(fitAddon);
    term.open(container);
    termRef.current = term;
    fitRef.current = fitAddon;
    receivedRawRef.current = false;
    wroteFallbackRef.current = false;

    // Guard against `@xterm/xterm@6.0.0` double-firing `onData` (`_keyDown` + `_keyPress`)
    // when Chromium/Windows/IME/WebView still dispatches `keypress` after `keydown` preventDefault().
    let inKeyDown = false;
    let emittedInCurrentKeyDown: string | null = null;

    // Allow Ctrl+Shift+C / Ctrl+Shift+V copy-paste naturally; let Shift+Esc escape focus to canvas
    term.attachCustomKeyEventHandler((ev) => {
      if (ev.type === "keydown" && ev.key === "Escape" && ev.shiftKey) {
        term.blur();
        return false;
      }
      // Let global canvas zoom/palette/save shortcuts pass through to window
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

    /**
     * Normalize WSL NTFS world-writable `dircolors` (`ow=34;42` / `tw=30;42` green-background blocks)
     * into crisp bold cyan directory text so `ls` directories like `target` / `crates` stay legible.
     */
    const writeNormalized = (bytes: Uint8Array) => {
      const text = decoder.decode(bytes, { stream: true });
      const cleaned = text.replace(
        /\x1b\[(?:[01]{1,2};)?(?:34;42|30;42|42;34|42;30)m/g,
        "\x1b[1;36m"
      );
      term.write(cleaned);
    };

    // Subscribe to live raw ANSI byte chunks first, then hydrate history
    const unsubRaw = subscribePtyRawBytes(widgetId, (bytes) => {
      if (disposed) return;
      if (!receivedRawRef.current && wroteFallbackRef.current) {
        term.reset();
        wroteFallbackRef.current = false;
      }
      receivedRawRef.current = true;
      writeNormalized(bytes);
    });

    void fetchPtyRawHistory(widgetId).then((hist) => {
      if (disposed) return;
      if (hist && hist.length > 0 && !receivedRawRef.current) {
        if (wroteFallbackRef.current) {
          term.reset();
          wroteFallbackRef.current = false;
        }
        receivedRawRef.current = true;
        writeNormalized(hist);
      } else if (!receivedRawRef.current && data.lines.length > 0) {
        // Fallback mirror only when raw ANSI history is unavailable (e.g. TUI peer)
        wroteFallbackRef.current = true;
        term.write(data.lines.map((l) => l.text).join("\r\n"));
      }
    });

    // Fit initially and whenever the canvas window resizes
    let resizeTimer: number | null = null;
    const doFit = () => {
      if (disposed) return;
      try {
        fitAddon.fit();
        if (term.rows > 2 && term.cols > 10) {
          onResizeRef.current(term.rows, term.cols);
        }
      } catch {
        // Container may be hidden during transition
      }
    };

    const initRaf = window.requestAnimationFrame(doFit);
    const observer = new ResizeObserver(() => {
      if (resizeTimer) window.clearTimeout(resizeTimer);
      resizeTimer = window.setTimeout(doFit, 60);
    });
    observer.observe(container);

    return () => {
      disposed = true;
      window.cancelAnimationFrame(initRaf);
      if (resizeTimer) window.clearTimeout(resizeTimer);
      observer.disconnect();
      unsubRaw();
      dataDisp.dispose();
      scrollDisp.dispose();
      term.dispose();
      termRef.current = null;
      fitRef.current = null;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [widgetId]);

  // Live-update xterm fontSize & refit without restarting the PTY session
  useEffect(() => {
    const term = termRef.current;
    const fitAddon = fitRef.current;
    if (!term || !fitAddon) return;
    if (term.options.fontSize !== fontSize) {
      term.options.fontSize = fontSize;
      try {
        fitAddon.fit();
        if (term.rows > 2 && term.cols > 10) {
          onResizeRef.current(term.rows, term.cols);
        }
      } catch {
        // Ignore fit error when hidden
      }
    }
  }, [fontSize]);

  // Fallback remote screen_lines sync (only when this terminal has NOT received raw ANSI bytes)
  useEffect(() => {
    if (receivedRawRef.current || !termRef.current || data.lines.length === 0) {
      return;
    }
    const term = termRef.current;
    wroteFallbackRef.current = true;
    term.reset();
    term.write(data.lines.map((l) => l.text).join("\r\n"));
  }, [data.lines]);

  // Follow / jump-to-peer / Sync scroll override (guarded against echo loop)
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
      className="h-full w-full overflow-hidden bg-[#0b0e14] p-2.5 pr-4"
    >
      <div ref={hostRef} className="h-full w-full" />
    </div>
  );
}
