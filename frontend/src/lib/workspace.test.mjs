// Run with Node 22.18+ via node --test src/lib/workspace.test.mjs
import assert from "node:assert/strict";
import {beforeEach, test} from "node:test";
import {saveLocalFile, selectBridgeRoom, sendRustPtyInput, fetchPtyRawHistory} from "./bridge.ts";
import {acknowledgeFile, editBinding, linesToTerminalLines, patchTerminalLines, rustWidgetToCanvas, updateWidgetContent} from "./widgetCodec.ts";
import {RoomQueue} from "./roomQueue.ts";
import {applyWidgetChange, linesFromText, textFromLines} from "./widgetPatch.ts";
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
    get length() { return storage.size; }, key: i => [...storage.keys()][i] ?? null,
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

test("reconnecting a mounted document never adopts an external edit as the autosave baseline", async () => {
  const w = doc("draft");
  rememberMount("scope", w.id, "notes.md");
  w.data.file = editBinding(acknowledgeFile(w.data.file, "original", "original", "notes.md"), "draft");
  mock(() => response({path: "notes.md", content: "external"}));
  assert.equal(await verifyMount("scope", w), null);
  assert.deepEqual(requests, []);
  mock(() => response({}, 409));
  assert.equal((await saveLocalFile(w.data.file, w.data.content)).ok, false);
  assert.equal(requests[0][1].expected_content, "original");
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

test("view persistence writes only changed scroll preferences or the camera header", () => {
  const a = doc(), b = {...doc(), id:"two"};
  const camera = {x:10, y:30, zoom:1};
  const writes = [];
  const setItem = localStorage.setItem;
  localStorage.setItem = (key,value) => { writes.push(key); setItem(key,value); };
  saveView("scope", camera, a.id, true, [a,b]);
  writes.length = 0;
  saveView("scope", camera, a.id, true, [a,b]);
  saveView("scope", camera, a.id, true, [{...a},b]);
  assert.deepEqual(writes, []);
  a.scrollRatio = .35;
  saveView("scope", camera, a.id, true, [a,b]);
  assert.deepEqual(writes, ["scope.scroll.one"]);
  camera.y = 40;
  saveView("scope", camera, a.id, true, [a,b]);
  assert.deepEqual(writes, ["scope.scroll.one", "scope"]);
  saveView("scope", camera, a.id, true, [a]);
  assert.ok(!storage.has("scope.scroll.two"));
  assert.deepEqual(readView("scope"), {camera,selectedId:a.id,autoSave:true,
    widgets:{one:{scroll:.35,source:false}}});
});

test("legacy document preferences migrate on the next successful view save", () => {
  const camera = {x:10,y:20,zoom:1};
  const old = {camera, selectedId:"one", autoSave:false, widgets:{one:{scroll:.4, source:true}}};
  storage.set("scope", JSON.stringify(old));
  assert.deepEqual(readView("scope"), old);
  const w = doc();
  w.data.viewMode = "source";
  w.scrollRatio = .4;
  saveView("scope",camera,"one",false,[w]);
  assert.deepEqual(readView("scope"), old);
  assert.ok(storage.has("scope.scroll.one"));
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

test("unassigned drafts persist one changed window and keep other tabs' records", () => {
  const a = doc("A"), b = {...doc("B".repeat(30000)),id:"two"};
  assert.ok(saveOffline([a,b]));
  const writes = [];
  const setItem = localStorage.setItem;
  localStorage.setItem = (key, value) => { writes.push(value); setItem(key,value); };
  assert.ok(saveOffline([a,b]));
  assert.ok(saveOffline([{...a,scrollRatio:.8},b]));
  assert.deepEqual(writes, []);
  assert.ok(saveOffline([doc("C"),b]));
  assert.equal(writes.length, 1);
  assert.deepEqual(JSON.parse(writes[0]).kind.Text.lines, ["C"]);
  const otherKey = [...storage.keys()].find(key => key.endsWith(".two"));
  const other = {...row("B updated elsewhere"),id:"two"};
  storage.set(otherKey, JSON.stringify(other));
  assert.ok(saveOffline([]));
  assert.deepEqual(loadOffline().map(w => w.data.content), ["B updated elsewhere"]);
});

test("interrupted scratchpad migration recovers a mix of legacy and updated entries", () => {
  const key = "tcanvas.unassigned." + window.location.origin;
  storage.set(key, JSON.stringify([row("A"), {...row("B"),id:"two"}]));
  const initial = loadOffline();
  assert.equal(initial.length, 2);
  const save = localStorage.setItem;
  localStorage.setItem = (key,value) => {
    if (key.endsWith(".two")) throw new Error("quota");
    save(key,value);
  };
  assert.equal(saveOffline([doc("updated"),initial[1]]), false);
  assert.ok(storage.has(key));
  const recovered = loadOffline();
  assert.deepEqual(recovered.map(w => w.data.content), ["updated","B"]);
  localStorage.setItem = save;
  assert.ok(saveOffline(recovered));
  assert.ok(!storage.has(key));
  assert.ok(saveOffline([]));
  assert.deepEqual(loadOffline(), []);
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

test("typing and dragging one document never serialize the rest of the outbox", t => {
  const q = queue();
  q.pause();
  q.edit(doc("big".repeat(50000)));
  const stringify = JSON.stringify;
  const serialized = [];
  t.mock.method(JSON, "stringify", (value, ...args) => {
    if (Array.isArray(value)) serialized.push(value[0]);
    return stringify(value, ...args);
  });
  const other = {...doc("small"), id: "two"};
  q.edit(other);
  q.move({...other, x: 50});
  q.remove("two");
  assert.deepEqual(serialized, ["two", "two", "two"]);
  assert.equal(storage.size, 2);
});

test("the next mutation retries earlier writes after a draft cache failure", () => {
  const q = queue();
  q.pause();
  const setItem = localStorage.setItem;
  localStorage.setItem = () => {throw new Error("full");};
  q.edit(doc("previous failed write"));
  localStorage.setItem = setItem;
  q.edit({...doc("later write"), id: "two"});
  assert.deepEqual(queue().snapshot([]).map(w => w.kind.Text.lines[0]), ["previous failed write", "later write"]);
});

const rev = updated_ts => ({updated_ts, updated_by: "bridge"});
const versioned = (text, ts = 1) => ({...row(text), ...rev(ts)});
const delta = (ts, from, to, insert) => ({
  id: "one", base: rev(ts), revision: rev(ts + 1),
  change: {op: "text", patch: {from, to, insert}},
});

test("large draft writes are bounded splices and recover the latest contents, geometry and base", async () => {
  const text = "中🦀".repeat(12000);
  const q = queue();
  q.pause();
  q.snapshot([versioned(text)]);
  q.edit(doc(text + "a"));
  const writes = [];
  const save = localStorage.setItem;
  localStorage.setItem = (k, value) => { writes.push(value.length); save(k, value); };
  const next = text + "bc\nd";
  q.edit(doc(text + "b"));
  q.edit(doc(next));
  q.move({...doc(next), x: 48});
  assert.equal(writes.length, 3);
  assert.ok(writes.every(n => n < 512));
  assert.equal(storage.size, 2);
  const restored = queue();
  const [w] = restored.snapshot([versioned(text)]);
  assert.equal(w.x, 48);
  assert.deepEqual(w.kind.Text.lines, [text + "bc", "d"]);
  mock(path => response(path.endsWith("patch") ? rev(2) : {ok: true}));
  assert.ok(await restored.flush());
  assert.deepEqual(requests[0][1].base, rev(1));
  assert.equal(requests[0][1].change.patch.insert, "bc\nd");
  assert.equal(storage.size, 0);
});

test("a delayed replay cannot remove another tab's newer large draft delta", async () => {
  const text = "base".repeat(5000);
  const first = queue();
  first.pause();
  first.snapshot([versioned(text)]);
  first.edit(doc(text + "x"));
  first.edit(doc(text + "xy"));
  const replay = queue();
  replay.snapshot([versioned(text)]);
  const gate = Promise.withResolvers();
  mock(() => gate.promise);
  const saving = replay.flush();
  first.edit(doc(text + "xyz"));
  gate.resolve(response(rev(2)));
  assert.ok(await saving);
  const [w] = queue().snapshot([versioned("peer", 3)]);
  assert.deepEqual(w.kind.Text.lines, [text + "xyz"]);
});

test("multi-tab large drafts retain independent checkpoints, code pins and conflict recovery", async () => {
  const lines = ["let a = 1;".repeat(2000), "line two"];
  const source = {...versioned(""), kind: {Code: {title: "x", language: "rs", lines}}};
  const tabs = [queue(), queue()];
  for (const [i, q] of tabs.entries()) {
    q.pause();
    q.snapshot([source]);
    const w = rustWidgetToCanvas(source);
    q.edit(w);
    w.data.content += i;
    w.data.pinnedRange = [i+1,i+1];
    q.edit(w);
  }
  const copies = queue().snapshot([source]).filter(w => w.id !== "one");
  assert.equal(copies.length, 2);
  for (const [i, copy] of copies.entries()) {
    assert.equal(copy.kind.Code.lines[1], "line two" + i);
    assert.deepEqual(copy.kind.Code.pinned_range, [i+1, i+1]);
    assert.equal(copy.kind.Code.file_path, null);
  }
  const reopened = queue();
  assert.deepEqual(reopened.snapshot([source]).filter(w => w.id !== "one"), JSON.parse(JSON.stringify(copies)));
  assert.ok(await reopened.flush());
  assert.equal(storage.size, 0);
});

test("an interrupted large draft rollover leaves the previous checkpoint and delta intact", () => {
  const q = queue();
  q.pause();
  const text = "x".repeat(10000);
  q.edit(doc(text));
  q.edit(doc(text + "2"));
  const save = localStorage.setItem;
  localStorage.setItem = () => {throw new Error("quota");};
  q.edit(doc("z".repeat(10000)));
  localStorage.setItem = save;
  assert.deepEqual(queue().snapshot([])[0].kind.Text.lines, [text + "2"]);
  q.edit(doc("z".repeat(10000) + "3"));
  assert.equal(storage.size, 1);
  assert.deepEqual(queue().snapshot([])[0].kind.Text.lines, ["z".repeat(10000) + "3"]);
});

test("a lost creation response cannot overwrite a subsequent edit on replay", async () => {
  const original = queue();
  original.edit(doc("first"));
  mock(() => { throw Error("lost acknowledgment"); });
  assert.equal(await original.flush(), false);
  original.pause();
  let copy;
  const restored = queue(w => { copy = w; });
  restored.snapshot([versioned("newer", 2)]);
  mock((_path, req) => req.create_only ? response({}, 409) : response(req));
  assert.equal(await restored.flush(), false);
  assert.ok(requests.every(([path, req]) => path === "/api/widget/upsert" && req.create_only));
  assert.notEqual(copy.id, "one");
  assert.equal(copy.kind.Text.file_path, null);
  assert.deepEqual(copy.kind.Text.lines, ["first"]);
  restored.pause();
});

test("legacy room arrays retain their checked baseline and clear after acknowledgment", async () => {
  storage.set("room", JSON.stringify([["one", {edit: {...row("mine"), base_content:"A"}}]]));
  const restored = queue();
  restored.snapshot([row("A")]);
  assert.ok(await restored.flush());
  assert.equal(requests[0][1].base_content, "A");
  assert.equal(requests[0][1].create_only, undefined);
  assert.equal(storage.size, 0);
});

test("same-widget drafts in two tabs recover separately without replacing the room document", async () => {
  const first = queue(), second = queue();
  for (const tab of [first, second]) {
    tab.pause();
    tab.snapshot([versioned("original")]);
  }
  first.edit(doc("tab A"));
  second.edit(doc("tab B"));
  first.edit(doc("newer tab A"));
  const reopened = queue().snapshot([versioned("original")]);
  const copies = reopened.filter(w => w.id !== "one");
  assert.deepEqual(copies.map(w => w.kind.Text.lines[0]).sort(), ["newer tab A","tab B"]);
  assert.ok(copies.every(w => w.kind.Text.file_path === null));
  const again = queue();
  const reloaded = again.snapshot([versioned("original")]);
  assert.deepEqual(reloaded.map(w => w.id).sort(), reopened.map(w => w.id).sort());
  assert.ok(await again.flush());
  assert.equal(requests.length, 2);
  assert.ok(requests.every(([, req]) => req.id !== "one" && req.create_only));
  assert.equal(storage.size, 0);
});

test("a second tab opened after an edit cannot replace a still-live draft", () => {
  const first = queue();
  first.pause();
  first.snapshot([versioned("original")]);
  first.edit(doc("tab A"));
  const second = queue();
  second.pause();
  second.snapshot([versioned("original")]);
  second.edit(doc("tab B"));
  const rows = queue().snapshot([versioned("original")]);
  assert.deepEqual(rows.map(w => w.kind.Text.lines[0]).sort(), ["original","tab A","tab B"]);
});

test("a restored deletion never consumes another tab's edit or loops on a pending move", async () => {
  const first = queue(), second = queue(), third = queue();
  for (const tab of [first, second, third]) {
    tab.pause();
    tab.snapshot([versioned("original")]);
  }
  first.remove("one");
  second.edit(doc("kept"));
  third.move({...doc("original"), x:90});
  const restored = queue();
  const rows = restored.snapshot([versioned("original")]);
  assert.equal(rows.length, 1);
  assert.deepEqual(rows[0].kind.Text.lines, ["kept"]);
  assert.notEqual(rows[0].id, "one");
  assert.ok(await restored.flush());
  assert.deepEqual(requests.map(([url]) => url).sort(), ["/api/widget/delete","/api/widget/upsert"]);
  assert.equal(storage.size, 0);
});

test("a late move acknowledgment does not hide the next peer's layout", async () => {
  const q = queue(), gate = Promise.withResolvers();
  q.snapshot([versioned("A")]);
  q.move({...doc("A"), x:100});
  mock(() => gate.promise);
  const moving = q.flush();
  assert.equal(q.layoutOverlay({...row(), x:50}).x, 100);
  assert.equal(q.layoutOverlay({...row(), x:100}), undefined);
  assert.equal(q.layoutOverlay({...row(), x:275}), undefined);
  assert.equal(q.incoming({...versioned("AB", 2), x:275}).x, 275);
  gate.resolve(response({ok:true}));
  assert.ok(await moving);
});

test("an earlier move echo cannot hide the next local drag", async () => {
  const q = queue(), gate = Promise.withResolvers();
  q.snapshot([versioned("A")]);
  q.move({...doc("A"), x:100});
  mock(() => gate.promise);
  const moving = q.flush();
  q.move({...doc("A"), x:330});
  assert.equal(q.layoutOverlay({...row(), x:100}).x, 330);
  gate.resolve(response({ok:true}));
  assert.ok(await moving);
  assert.deepEqual(requests.map(([, req]) => req.x), [100, 330]);
});

test("merged image pins can update without advancing the content revision", () => {
  const q = queue();
  const image = {...versioned(""), kind:{Image:{title:"i", data_url:"image", filename:"i", pins:[]}}};
  q.snapshot([image]);
  const pin = {id:"a", peer_id:"alice", peer_name:"A", color:"#fff", nx:25, ny:50};
  const other = {...pin, id:"b", peer_id:"bob"};
  const kind = q.patch({id:"one", base:rev(1), revision:rev(1), change:{op:"pins", pins:[pin, other]}});
  assert.deepEqual(kind.Image.pins, [pin,other]);
  assert.equal(kind.Image.data_url, "image");
  const moved = {...pin, nx:40};
  assert.deepEqual(q.patch({...delta(1), change:{op:"pin", pin:moved}}).Image.pins, [other, moved]);
});

test("a single edit in a large document sends only its UTF-16 splice and version", async () => {
  const prefix = "🦀".repeat(50000);
  const q = queue();
  q.snapshot([versioned(prefix + "旧文")]);
  q.edit(doc(prefix + "新\n文"));
  mock(() => response(rev(2)));
  assert.equal(await q.flush(), true);
  assert.deepEqual(requests, [["/api/widget/patch", {
    room_token: "test", id: "one", base: rev(1),
    change: {op: "text", patch: {from: 100000, to: 100001, insert: "新\n"}},
  }]]);
  assert.deepEqual(q.patch(delta(1, 100000, 100001, "新\n")).Text.lines, [prefix + "新", "文"]);
  assert.equal(q.patch(delta(1, 0, 1, "stale")), undefined);
});

test("splices across newlines reuse unchanged text and match UTF-16 string replacement", () => {
  for (const before of ["", "\n", "a\n\nb\n", "abc\r\n中\nxyz", "😀\n中文\n🦀"]) {
    const kind = {Text: {lines: linesFromText(before)}};
    const offsets = [0];
    for (const c of before) offsets.push(offsets.at(-1) + c.length);
    for (const from of offsets) for (const to of offsets) {
      if (to < from) continue;
      for (const insert of ["", "z", "hi\n🚀\n"]) {
        const after = before.slice(0, from) + insert + before.slice(to);
        const next = applyWidgetChange(kind, {op: "text", patch: {from, to, insert}});
        assert.deepEqual(next.Text.lines, after.split("\n"));
        assert.equal(textFromLines(next.Text.lines), after);
      }
    }
    assert.deepEqual(kind.Text.lines, before.split("\n"));
  }
  const code = {Code: {lines: ["first", "second"]}};
  const updated = applyWidgetChange(code, {op:"code", patch:null, pinned_range:[1,2]});
  assert.equal(updated.Code.lines, code.Code.lines);
  assert.equal(applyWidgetChange(code, {op:"code", patch:{from:0, to:13, insert:""}}), undefined);
});

test("a late HTTP response cannot hide the next writer or roll back the patch baseline", async () => {
  const q = queue();
  q.snapshot([versioned("A")]);
  const gate = Promise.withResolvers();
  mock(() => gate.promise);
  q.edit(doc("AB"));
  const saving = q.flush();
  assert.deepEqual(q.patch(delta(1, 1, 1, "B")).Text.lines, ["AB"]);
  assert.deepEqual(q.patch(delta(2, 2, 2, "C")).Text.lines, ["ABC"]);
  gate.resolve(response(rev(2)));
  assert.ok(await saving);
  q.edit(doc("ABC!"));
  mock(() => response(rev(4)));
  assert.ok(await q.flush());
  assert.deepEqual(requests[1][1].base, rev(3));
  assert.deepEqual(requests[1][1].change.patch, {from: 3, to: 3, insert: "!"});
});

test("pending typing is applied to the last acknowledged revision even if SSE is behind", async () => {
  const q = queue();
  q.snapshot([versioned("a")]);
  const gate = Promise.withResolvers();
  mock(() => requests.length === 1 ? gate.promise : response(rev(3)));
  q.edit(doc("ab"));
  const saving = q.flush();
  q.edit(doc("abc"));
  gate.resolve(response(rev(2)));
  assert.ok(await saving);
  assert.deepEqual(requests[1][1].base, rev(2));
  assert.deepEqual(requests[1][1].change.patch, {from: 2, to: 2, insert: "c"});
  assert.deepEqual(q.patch(delta(1, 1, 1, "b")).Text.lines, ["abc"]);
  assert.deepEqual(q.patch(delta(2, 2, 2, "c")).Text.lines, ["abc"]);
});

test("offline patch conflict preserves an unbound copy and never patches a different revision", async () => {
  const original = queue();
  original.snapshot([versioned("base")]);
  original.pause();
  original.edit(doc("draft"));
  let recovered;
  const restored = queue(w => { recovered = w; });
  restored.snapshot([versioned("concurrent", 2)]);
  assert.equal(await restored.flush(), false);
  assert.deepEqual(requests, []);
  assert.deepEqual(recovered.kind.Text.lines, ["draft"]);
  assert.equal(recovered.kind.Text.file_path, null);
  assert.equal(recovered.base, undefined);
  restored.pause();
});

test("code pinning omits the source and patching preserves independent UI fields", async () => {
  const q = queue();
  const code = {...versioned(""), kind: {Code: {title: "a.rs", language: "Rust", lines: ["fn main() {}"]}}};
  q.snapshot([code]);
  const local = rustWidgetToCanvas(code);
  local.data.pinnedRange = [1, 1];
  q.edit(local);
  mock(() => response(rev(2)));
  assert.ok(await q.flush());
  assert.deepEqual(requests[0][1].change, {op:"code", patch:null, pinned_range:[1,1]});
  const kind = q.patch({...delta(1), change: requests[0][1].change});
  const view = updateWidgetContent({...local, x:91, comments: [{id:"c"}]}, kind);
  assert.equal(view.x, 91);
  assert.deepEqual(view.comments, [{id:"c"}]);
  assert.equal(view.data.file, local.data.file);
  assert.deepEqual(view.data.pinnedRange, [1,1]);
});

test("a pending image pin overlays the other user's pin without storing or sending image bytes", async () => {
  const q = queue();
  const image = {...versioned(""), kind:{Image:{title:"i", data_url:"large-image", filename:"i", pins:[]}}};
  const pin = {id:"a", peer_id:"self", peer_name:"A", color:"#fff", nx:25, ny:50};
  const other = {...pin, id:"b", peer_id:"peer"};
  q.snapshot([image]);
  q.pin("one", pin);
  assert.equal(storage.size, 1);
  assert.ok(![...storage.values()].some(payload => payload.includes("large-image")));
  assert.deepEqual(q.patch({...delta(1), change:{op:"pin", pin:other}}).Image.pins, [other, pin]);
  mock(() => response(rev(3)));
  assert.ok(await q.flush());
  assert.deepEqual(requests[0][1], {id:"one", room_token:"test", change:{op:"pin", pin}});
});

test("terminal row splices retain unchanged rows and renumber the shifted suffix", () => {
  const prior = linesToTerminalLines("term", ["one","two","three"]);
  const next = patchTerminalLines("term", prior, 1, 2, ["a", "b"]);
  assert.equal(prior[0], next[0]);
  assert.deepEqual(next, linesToTerminalLines("term", ["one", "a", "b", "three"]));
  assert.deepEqual(patchTerminalLines("term", next, 1, 3, []), linesToTerminalLines("term", ["one","three"]));
});
