import type {Revision, RustImagePin, RustWidgetKind, WidgetChange} from "./bridge.ts";
import {textDiff} from "./textDiff.ts";

export type VersionedKind = Revision & {kind: RustWidgetKind};

// Wire line arrays are immutable. Share the text across the stream baseline,
// the local editor and the outbox until the last reference to a revision dies.
const textByLines = new WeakMap<string[], string>();

export function linesFromText(text: string) {
  const lines = text.split("\n");
  textByLines.set(lines, text);
  return lines;
}

export function textFromLines(lines: string[]) {
  const known = textByLines.get(lines);
  if (known !== undefined) return known;
  const text = lines.join("\n");
  textByLines.set(lines, text);
  return text;
}

function spliceLines(lines: string[], from: number, to: number, insert: string) {
  const text = textFromLines(lines);
  if (!Number.isSafeInteger(from) || !Number.isSafeInteger(to) ||
      from < 0 || to < from || to > text.length) return;
  // Offsets, including line separators, are UTF-16. An offset exactly at a
  // newline belongs to the end of the preceding line.
  let first = 0, start = 0;
  while (first < lines.length && start + lines[first].length < from) {
    start += lines[first++].length + 1;
  }
  let last = first, end = start + (lines[first]?.length ?? 0);
  while (end < to) end += 1 + lines[++last].length;
  const middle = text.slice(start, from) + insert + text.slice(to, end);
  const next = lines.slice(0, first).concat(middle.split("\n"), lines.slice(last + 1));
  textByLines.set(next, text.slice(0, from) + insert + text.slice(to));
  return next;
}

export function revisionOf({updated_ts, updated_by}: Revision): Revision | undefined {
  if (Number.isSafeInteger(updated_ts) && updated_by) return {updated_ts, updated_by};
}

export function sameRevision(a: Revision, b: Revision) {
  return a.updated_ts === b.updated_ts && a.updated_by === b.updated_by;
}

export function newer(a: Revision, b: Revision) {
  return a.updated_ts > b.updated_ts || (a.updated_ts === b.updated_ts && a.updated_by > b.updated_by);
}

export function content({kind}: {kind: RustWidgetKind}) {
  if ("Text" in kind) return textFromLines(kind.Text.lines);
  if ("Code" in kind) return textFromLines(kind.Code.lines);
}

export function documentChange(before: RustWidgetKind, after: RustWidgetKind): WidgetChange | null {
  if ("Text" in before && "Text" in after) {
    const patch = textDiff(textFromLines(before.Text.lines), textFromLines(after.Text.lines));
    return patch && {op: "text", patch};
  }
  if ("Code" in before && "Code" in after) {
    const patch = textDiff(textFromLines(before.Code.lines), textFromLines(after.Code.lines));
    const pinned_range = after.Code.pinned_range ?? null;
    if (!patch && String(before.Code.pinned_range ?? null) === String(pinned_range)) return null;
    return {op: "code", patch, pinned_range};
  }
  return null;
}

export function withPin(kind: RustWidgetKind, pin: RustImagePin): RustWidgetKind {
  if (!("Image" in kind)) return kind;
  const pins = kind.Image.pins.filter(p => p.peer_id !== pin.peer_id);
  return {Image: {...kind.Image, pins: [...pins, pin]}};
}

export function applyWidgetChange(kind: RustWidgetKind, change: WidgetChange): RustWidgetKind | undefined {
  if (change.op === "pins") return "Image" in kind ? {Image: {...kind.Image, pins: change.pins}} : undefined;
  if (change.op === "pin") return "Image" in kind ? withPin(kind, change.pin) : undefined;
  if (change.op === "text" && "Text" in kind) {
    const {from, to, insert} = change.patch;
    const lines = spliceLines(kind.Text.lines, from, to, insert);
    return lines && {Text: {...kind.Text, lines}};
  }
  if (change.op === "code" && "Code" in kind) {
    const patch = change.patch;
    const lines = patch ? spliceLines(kind.Code.lines, patch.from, patch.to, patch.insert) : kind.Code.lines;
    return lines && {Code: {...kind.Code, lines, pinned_range: change.pinned_range}};
  }
}
