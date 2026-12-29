import assert from "node:assert/strict";
import { test } from "node:test";
import { history, undo } from "@codemirror/commands";
import { EditorState } from "@codemirror/state";
import { history as richHistory, undo as richUndo } from "@tiptap/pm/history";
import { schema } from "@tiptap/pm/schema-basic";
import { EditorState as RichState, TextSelection } from "@tiptap/pm/state";
import { changedText, isLocalTextChange, remoteMarkdownTransaction, remoteTextTransaction } from "./editorSync.ts";
import { textDiff } from "./textDiff.ts";

test("text changes keep equal edges and never split UTF-16 pairs", () => {
  assert.equal(textDiff("same", "same"), null);
  assert.deepEqual(textDiff("a中\nz", "a中\n!z"), { from: 3, to: 3, insert: "!" });
  assert.deepEqual(textDiff("aaaa", "aa"), { from: 2, to: 4, insert: "" });
  assert.deepEqual(textDiff("a😀z", "a😁z"), { from: 1, to: 3, insert: "😁" });
  assert.deepEqual(textDiff("a😀z", "a🨀z"), { from: 1, to: 3, insert: "🨀" });
});

test("CodeMirror mirrors multi-cursor typing, remote changes and undo without flattening the document", () => {
  const initial = EditorState.create({ doc: "中\r\n😀 abc\nend", extensions: [history()] });
  const local = initial.update({changes: [
    { from: 0, insert: "!" },
    { from: 2, to: 4, insert: "🦀\n" },
    { from: 9, to: 12 },
  ]});
  let mirror = changedText(initial.doc.toString(), local.changes);
  assert.equal(mirror, local.state.doc.toString());
  assert.equal(remoteTextTransaction(local.state, mirror, mirror), null);
  const remote = remoteTextTransaction(local.state, "new\r\n" + mirror, mirror);
  mirror = changedText(mirror, remote.changes);
  assert.equal(mirror, remote.state.doc.toString());
  assert.ok(undo({ state: remote.state, dispatch: tr => {
    assert.equal(changedText(mirror, tr.changes), tr.state.doc.toString());
  }}));
});

test("CodeMirror maps selections through a remote edit without echoing or undoing it", () => {
  const initial = EditorState.create({ doc: "a\r\nbcd", extensions: [history()] });
  assert.equal(remoteTextTransaction(initial, "a\r\nbcd"), null);
  const local = initial.update({ changes: { from: 5, insert: "!" }, selection: { anchor: 3, head: 5 } });
  assert.ok(isLocalTextChange(local));
  const remote = remoteTextTransaction(local.state, "a😃\r\nbcd!");
  assert.equal(isLocalTextChange(remote), false);
  assert.deepEqual(remote.state.selection.main.toJSON(), { anchor: 5, head: 7 });
  const changes = [];
  remote.changes.iterChanges((from, to, _a, _b, text) => changes.push([from, to, text.toString()]));
  assert.deepEqual(changes, [[1, 1, "😃"]]);
  let reverted;
  assert.ok(undo({ state: remote.state, dispatch: tr => { reverted = tr.state; } }));
  assert.equal(reverted.doc.toString(), "a😃\nbcd");
});

const paragraph = text => schema.node("paragraph", null, text ? schema.text(text) : null);
const doc = (...blocks) => schema.node("doc", null, blocks);

test("rendered Markdown maps the caret and keeps local undo isolated", () => {
  const before = doc(paragraph("aa"), paragraph("text"));
  let state = RichState.create({
    doc: before, selection: TextSelection.create(before, 7), plugins: [richHistory()],
  });
  assert.equal(remoteMarkdownTransaction(state, before), null);
  state = state.apply(state.tr.insertText("!"));
  const next = doc(paragraph("aaa"), paragraph("te!xt"));
  const tr = remoteMarkdownTransaction(state, next);
  assert.equal(tr.getMeta("preventUpdate"), true);
  assert.equal(tr.selection.head, 9);
  assert.equal(tr.steps[0].from, 3);
  assert.equal(tr.steps[0].to, 3);
  state = state.apply(tr);
  assert.ok(state.doc.eq(next));
  assert.ok(richUndo(state, change => { state = state.apply(change); }));
  assert.ok(state.doc.eq(doc(paragraph("aaa"), paragraph("text"))));
});

test("Markdown handles repeated blocks, empty paragraphs, marks and structural edits", () => {
  const docs = [
    doc(paragraph("")),
    doc(paragraph("😀"), paragraph("😀")),
    doc(paragraph("😁")),
    doc(schema.node("blockquote", null, paragraph("😀")), paragraph("")),
    doc(schema.node("paragraph", null, schema.text("😀", [schema.mark("strong")]))),
  ];
  for (const original of docs) {
    const state = RichState.create({ doc: original });
    for (const next of docs) {
      const tr = remoteMarkdownTransaction(state, next);
      assert.ok((tr ? state.apply(tr) : state).doc.eq(next));
    }
  }
});
