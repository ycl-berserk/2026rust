import assert from "node:assert/strict";
import { test } from "node:test";
import * as bridge from "../lib/bridge.ts";
import { RoomQueue } from "../lib/roomQueue.ts";
import { revisionOf } from "../lib/widgetPatch.ts";
import { Playground } from "./room.ts";

function openRoom() {
  const room = new Playground(1280, 800, "print('你好')");
  bridge.installLocalRoom(room);
  bridge.selectBridgeRoom(room.snapshot().status.room_token);
  const events = [];
  const stop = bridge.subscribeRustEvents(event => events.push(event));
  const get = id => room.snapshot().widgets.find(w => w.id === id);
  return {room, events, stop, get};
}

test("the editor resumes without storage and applies ordered edits across a drag", async () => {
  const {events, get} = openRoom();
  const initial = await bridge.fetchFullState();
  assert.equal(events[0].type, "presence_session");
  assert.equal(events[0].node_id, initial.status.node_id);
  const queue = new RoomQueue(null, count => assert.equal(count, 0), assert.fail, assert.fail);
  queue.snapshot(initial.widgets);
  queue.resume();
  const id = "code", base = revisionOf(get(id));
  const box = {id, x: 90, y: 24, width: 480, height: 320, z_index: 9};
  assert.ok(await bridge.moveResizeRustWidget(box));
  assert.deepEqual(events.at(-1), {type: "widget_move_resize", ...box});
  const change = {op: "code", patch: {from: 7, to: 9, insert: "翠鸟🐦"}, pinned_range: [1, 1]};
  const revision = await bridge.patchRustWidget(id, base, change, assert.fail);
  assert.deepEqual(events.at(-1), {type: "widget_patch", id, base, change, revision});
  assert.deepEqual(queue.patch(events.at(-1)).Code.lines, ["print('翠鸟🐦')"]);
  await bridge.patchRustWidget(id, revision, {...change, patch: null, pinned_range: null}, assert.fail);
  assert.deepEqual(queue.patch(events.at(-1)), get(id).kind);
  assert.equal(get(id).kind.Code.pinned_range, null);
  assert.equal(get(id).x, box.x);
});

test("image pins move per author and resolving a comment preserves the image revision", async () => {
  const {events, get} = openRoom();
  const id = "image", color = "#abcdef";
  const pin = {id: "marker", peer_id: "a", peer_name: "A", color, nx: 700, ny: 800};
  for (const nx of [100, pin.nx]) {
    await bridge.patchRustWidget(id, undefined, {op: "pin", pin: {...pin, nx}}, assert.fail);
  }
  assert.deepEqual(get(id).kind.Image.pins, [pin]);
  const before = revisionOf(get(id));
  const comment = await bridge.addRustComment({widget_id: id, body: "这里", anchor: "Pin", author_color: color});
  assert.deepEqual(events.at(-1), {type: "comment_added", widget_id: id, comment});
  const request = {widget_id: id, comment_id: comment.id, resolved: true};
  assert.ok(await bridge.resolveRustComment(request));
  assert.deepEqual(events.at(-1), {type: "comment_resolved", ...request});
  assert.deepEqual(get(id).comments, [{...comment, resolved: true}]);
  assert.deepEqual(revisionOf(get(id)), before);
});

test("undo and clear affect only ink, and reopening starts an independent room", async () => {
  const {room, events, stop, get} = openRoom();
  const color = {r: 5, g: 6, b: 7};
  const stroke = {id: "s", color, width10: 20, points: [{x10: 2, y10: 5}]};
  assert.deepEqual(await bridge.upsertCanvasStroke(stroke), {id: "s"});
  assert.equal(events.at(-1).stroke.id, "s");
  assert.ok(await bridge.deleteCanvasStroke("s"));
  assert.deepEqual(room.snapshot().strokes, []);
  await bridge.upsertCanvasStroke(stroke);
  await bridge.sendCanvasPixels([{x: 1, y: 2, color}]);
  assert.equal(room.snapshot().pixels.length, 1);
  assert.ok(await bridge.clearCanvasPixels());
  assert.deepEqual(events.at(-1), {type: "state_snapshot", widgets: room.snapshot().widgets, strokes: [], pixels: []});
  assert.deepEqual(room.snapshot().strokes, []);
  assert.deepEqual(room.snapshot().pixels, []);
  assert.ok(get("notes"));
  stop();
  assert.ok(await bridge.deleteRustWidget("notes"));
  assert.equal(events.at(-1).type, "state_snapshot");
  assert.equal(get("notes"), undefined);
  assert.ok(openRoom().get("notes"));
  assert.equal(get("notes"), undefined);
});
