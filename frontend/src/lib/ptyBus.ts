type PtyRawListener = (bytes: Uint8Array, sessionId: string, history: boolean) => void;

const listeners = new Map<string, Set<PtyRawListener>>();

/**
 * Zero-React-render pub-sub bus delivering raw ANSI/VT100 byte chunks directly
 * from the Rust SSE stream into `xterm.js` instances at native terminal speed.
 */
export function emitPtyRawBytes(widgetId: string, bytes: Uint8Array, sessionId: string, history: boolean): void {
  const set = listeners.get(widgetId);
  if (!set) return;
  for (const fn of set) {
    fn(bytes, sessionId, history);
  }
}

export function subscribePtyRawBytes(
  widgetId: string,
  fn: PtyRawListener
): () => void {
  let set = listeners.get(widgetId);
  if (!set) {
    set = new Set();
    listeners.set(widgetId, set);
  }
  set.add(fn);
  return () => {
    set?.delete(fn);
    if (set && set.size === 0) {
      listeners.delete(widgetId);
    }
  };
}
