// Run with Node 22.18+ via node --test src/lib/workspace.test.mjs
import assert from "node:assert/strict";
import {beforeEach, test} from "node:test";
import {saveLocalFile, selectBridgeRoom, sendRustPtyInput, fetchPtyRawHistory} from "./bridge.ts";
import {acknowledgeFile, editBinding, rustWidgetToCanvas} from "./widgetCodec.ts";
import {RoomQueue} from "./roomQueue.ts";
import {AutoSave, loadOffline, readView, rememberMount, saveOffline, saveView, verifyMount} from "./workspaceState.ts";
import {roomArgs} from "./platform.ts";

const storage = new Map();
const requests = [];
const noop = () => {};
const response = (json, status = 200) => ({ok: status === 200, status, json: async () => json});
const row = (value = "A") => ({
  id: "one", x: 0, y: 0, width: 400, height: 250, z_index: 1,
  kind: {Text: {file_path: "notes.md", title: "notes.md", lines: [value]}},
});
const doc = value => rustWidgetToCanvas(row(value));
const queue = (recover = noop) => new RoomQueue("room", noop, noop, recover);
function mock(handler) {
  globalThis.fetch = async (url, args) => {
    const path = new URL(url).pathname;
    const req = JSON.parse(args.body);
    requests.push([path, req]);
    return handler(path, req);
  };
}
beforeEach(() => {
  requests.length = 0;
  storage.clear();
  globalThis.window = {location: new URL("http://localhost/"), clearTimeout, setTimeout, atob};
  Object.defineProperty(globalThis, "localStorage", {configurable: true, value: {
    getItem: k => storage.get(k), setItem: (k, v) => storage.set(k, v), removeItem: k => storage.delete(k),
  }});
  selectBridgeRoom("test");
  mock((path, req) => response(path.endsWith("upsert") ? req : {ok: true, path: req.path}));
});

test("incoming room paths do not become local write targets or imply disk sync", async () => {
  const widget = doc();
  assert.equal(widget.data.file.saveState, "unverified");
  assert.equal(await verifyMount("scope", widget), null);
  const scratch = row();
  scratch.kind.Text.file_path = null;
  const unbound = rustWidgetToCanvas(scratch);
  window.showSaveFilePicker = async () => {throw Error("cancel");};
  for (const file of [widget.data.file, unbound.data.file]) {
    assert.equal((await saveLocalFile(file, "B")).ok, false);
  }
  assert.deepEqual(requests, []);
  rememberMount("scope", widget.id, "notes.md");
  mock(() => response({path: "notes.md", content: "disk A"}));
  assert.equal(await verifyMount("scope", widget), "disk A");
  assert.equal(await verifyMount("other", widget), null);
});

test("a browser handle wins over an identically named file in the workspace", async () => {
  let written;
  const handle = {getFile: async () => new File(["A"], "notes.md"),
    createWritable: async () => ({write: value => {written = value;}, close: noop})};
  const file = acknowledgeFile(doc().data.file, "A", "A", "notes.md", handle);
  assert.ok((await saveLocalFile(file, "B")).ok);
  assert.equal(written, "B");
  assert.deepEqual(requests, []);
});

test("write confirmation tracks only the sent revision and uses a checked baseline", async () => {
  const file = acknowledgeFile(doc().data.file, "A", "B", "notes.md");
  assert.equal(file.saveState, "modified");
  assert.equal(file.savedSnapshot, "A");
  mock(() => response({}, 409));
  assert.equal((await saveLocalFile(file, "B")).ok, false);
  assert.equal(requests.length, 1);
  assert.equal(requests[0][1].expected_content, "A");
  assert.equal(requests[0][1].room_token, "test");
});

test("terminal events cannot starve a document timer, remote changes cannot write automatically", () => {
  let count = 0;
  window.setTimeout = () => ++count;
  window.clearTimeout = noop;
  const auto = new AutoSave();
  const w = doc("B");
  w.data.file = editBinding(acknowledgeFile(w.data.file, "A", "A", "notes.md"), "B");
  for (let i = 0; i < 100; ++i) auto.update([w, {type:"terminal", id:"two", data:{lines:[i]}}], noop);
  assert.equal(count, 1);
  const remote = rustWidgetToCanvas(row("C"), w);
  auto.update([remote], noop);
  assert.equal(count, 1);
});

test("manual flush orders content and layout, close cancels a pending upsert", async () => {
  const q = queue();
  q.snapshot([row()]);
  q.edit(doc("B"));
  q.move({...doc("B"), x: 92});
  assert.equal(await q.flush(), true);
  assert.equal(requests[0][1].base_content, "A");
  assert.equal(requests[1][1].x, 92);
  q.edit(doc("C"));
  q.remove("one");
  assert.equal(await q.flush(), true);
  assert.deepEqual(requests.map(([p]) => p), ["/api/widget/upsert", "/api/widget/move_resize", "/api/widget/delete"]);
});

test("an in-flight edit cannot overwrite later typing or run after a deletion", async () => {
  const q = queue();
  q.snapshot([row()]);
  q.edit(doc("B"));
  const gate = Promise.withResolvers();
  mock(async (path, req) => {await gate.promise; return response(path.endsWith("upsert") ? req : {ok:true});});
  const pending = q.flush();
  q.edit(doc("C"));
  assert.equal(q.incoming(row("B")).kind.Text.lines[0], "C");
  gate.resolve();
  assert.equal(await pending, true);
  assert.equal(requests[1][1].base_content, "B");
  q.edit(doc("D"));
  const next = q.flush();
  q.remove("one");
  assert.equal(await next, true);
  assert.equal(requests.at(-1)[0], "/api/widget/delete");
});

test("disconnected changes survive rehydration and conflict recovery uses an unbound copy", async () => {
  const q = queue();
  q.snapshot([row()]);
  q.pause();
  q.edit(doc("my edit"));
  let copy;
  const restored = queue(w => {copy = w;});
  const widgets = restored.snapshot([row("peer edit")]);
  assert.equal(widgets.length, 1);
  assert.deepEqual(widgets[0].kind.Text.lines, ["my edit"]);
  mock(() => response({}, 409));
  assert.equal(await restored.flush(), false);
  assert.notEqual(copy.id, "one");
  assert.equal(copy.kind.Text.file_path, null);
  assert.deepEqual(copy.kind.Text.lines, ["my edit"]);
  assert.equal(requests[0][1].base_content, "A");
  restored.pause();
});

test("camera, document views and autosave setting are local to the selected room", () => {
  const w = doc();
  w.scrollRatio = 0.4;
  w.data.viewMode = "source";
  const camera = {x: 100, y: 20, zoom: 1.4};
  saveView("one", camera, w.id, true, [w]);
  assert.deepEqual(readView("one"), {selectedId: w.id, camera, autoSave: true,
    widgets: {one: {scroll: 0.4, source: true}}});
  assert.deepEqual(readView("two"), {});
});

test("old shells start as read-only snapshots and ignore history from other sessions", async () => {
  const shell = rustWidgetToCanvas({...row(), kind: {Shell: {owner_name:"Owner", title:"Shell", screen_lines:["old"]}}});
  assert.equal(shell.data.session.state, "snapshot");
  mock(() => response({session_id:"one", data_b64:"YQ==", ok:true}));
  assert.equal(await fetchPtyRawHistory(shell.id, "two"), null);
  await sendRustPtyInput(shell.id, "a", "two");
  assert.equal(requests.at(-1)[1].session_id, "two");
});

test("scratchpads created before connection stay separate from room drafts", () => {
  const scratch = row("before first connection");
  scratch.kind.Text.file_path = null;
  saveOffline([rustWidgetToCanvas(scratch)]);
  assert.equal(loadOffline()[0].data.content, "before first connection");
  assert.deepEqual(queue().snapshot([]), []);
  assert.equal(requests.length, 0);
});

test("recent-room commands handle Unicode and special characters", () => {
  assert.equal(roomArgs("项目-2"), "--bind 127.0.0.1 --room=项目-2");
  for (const token of ["space here", "a'b", "one\ntwo", ""]) assert.equal(roomArgs(token), null);
});

test("finishing a request preserves unrelated browser tabs' drafts", async () => {
  const first = queue(), second = queue();
  second.pause();
  first.edit(doc("first"));
  second.edit({...doc("second"), id:"two"});
  await first.flush();
  const restored = queue().snapshot([]);
  assert.deepEqual(restored.map(w => w.id), ["two"]);
});
