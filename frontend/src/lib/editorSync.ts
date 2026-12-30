import { Transaction, type ChangeSet, type EditorState } from "@codemirror/state";
import type { Node } from "@tiptap/pm/model";
import type { EditorState as RichTextState } from "@tiptap/pm/state";
import { ReplaceStep } from "@tiptap/pm/transform";
import { textDiff } from "./textDiff.ts";

/** Apply CodeMirror's composed changes in the coordinates of the old document.
 * Only inserted fragments have to be converted from the editor's text tree. */
export function changedText(before: string, changes: ChangeSet): string {
  let result = "";
  let offset = 0;
  changes.iterChanges((from, to, _newFrom, _newTo, insert) => {
    result += before.slice(offset, from) + insert.toString();
    offset = to;
  });
  return result + before.slice(offset);
}

export function remoteTextTransaction(state: EditorState, content: string, before = state.doc.toString()) {
  if (content === before) return null;
  // CodeMirror represents CRLF and CR as one character, including in change offsets.
  const next = content.includes("\r") ? state.toText(content).toString() : content;
  const changes = textDiff(before, next);
  if (!changes) return null;
  return state.update({
    changes,
    annotations: [Transaction.remote.of(true), Transaction.addToHistory.of(false)],
  });
}

export function isLocalTextChange(tr: Transaction): boolean {
  return tr.docChanged && !tr.annotation(Transaction.remote);
}

export function remoteMarkdownTransaction(state: RichTextState, next: Node) {
  const start = state.doc.content.findDiffStart(next.content);
  if (start == null) return null;
  const end = state.doc.content.findDiffEnd(next.content);
  if (!end) return null;

  // A repeated prefix and suffix may overlap, e.g. "aa" becoming "aaa".
  const overlap = Math.max(0, start - Math.min(end.a, end.b));
  let tr = state.tr;
  const result = tr.maybeStep(new ReplaceStep(start, end.a + overlap, next.slice(start, end.b + overlap)));
  // A change spanning incompatible block boundaries may require a wider replacement.
  if (result.failed || !tr.doc.eq(next)) {
    tr = state.tr.replaceWith(0, state.doc.content.size, next.content);
  }
  return tr.setMeta("preventUpdate", true).setMeta("addToHistory", false);
}
