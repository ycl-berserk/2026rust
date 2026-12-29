import assert from "node:assert/strict";
import { test } from "node:test";
import { participantSnapshot, PresenceThrottle, scrollPresence, shouldSyncScroll } from "./presence.ts";
import { broadcastRustPresence, selectBridgeRoom, subscribeRustEvents } from "./bridge.ts";

const cursor = {
  node_id: "host", user_name: "Alice", color: "#abc",
  world_x: 15, world_y: 30, view_zoom_permille: 1200,
  active_widget_id: "document", scroll_permille: 2000, top_line: 3,
};

test("absence of browser presence never creates a cursor for a connected LAN node", () => {
  const nodes = [{ node_id: "host", user_name: "Alice" }];
  const live = participantSnapshot("self", nodes, [cursor, { ...cursor, node_id: "self" }], "online");
  assert.equal(live.peers.length, 1);
  assert.equal(live.peers[0].hasCursor, true);
  assert.equal(live.peers[0].viewZoom, 1.2);
  assert.equal(live.scroll.length, 1);
  assert.equal(live.scroll[0].scrollRatio, 0.2);
  const closed = participantSnapshot("self", nodes, [], "online");
  assert.equal(closed.peers[0].hasCursor, false);
  assert.deepEqual(closed.scroll, []);
  assert.equal(scrollPresence({ ...cursor, active_widget_id: null }), null);
});

test("presence sends the last pointer position and cancels queued packets on session changes", t => {
  let now = 0;
  t.mock.method(performance, "now", () => now);
  const timers = new Map();
  globalThis.window = {
    setTimeout(fn, delay) { timers.set(now + delay, fn); return now + delay; },
    clearTimeout(id) { timers.delete(id); },
  };
  t.after(() => { delete globalThis.window; });
  const throttle = new PresenceThrottle();
  const sent = [];
  const sample = (pos, force) => throttle.post(seq => sent.push([seq, pos]), force);
  sample(1);
  now = 12;
  sample(2);
  now = 40;
  sample(3);
  assert.deepEqual([...timers.keys()], [45]);
  assert.deepEqual(sent, [[1, 1]]);
  now = 45;
  timers.get(now)();
  assert.deepEqual(sent, [[1, 1], [2, 3]]);
  now = 50;
  sample(4);
  throttle.cancel();
  assert.equal(timers.size, 0);
  sample(5);
  sample(6);
  sample(7, true);
  assert.equal(timers.size, 0);
  assert.deepEqual(sent.slice(2), [[3, 5], [4, 7]]);
});

test("SSE pings refresh idle sessions without taking focus, replacing moves or reviving a closed tab", t => {
  let now = 0;
  t.mock.method(performance, "now", () => now);
  let stream;
  const sent = [];
  const oldSource = globalThis.EventSource;
  globalThis.EventSource = class extends EventTarget {
    constructor() { super(); stream = this; }
    close() {}
  };
  globalThis.window = { location: new URL("http://localhost/"), setTimeout, clearTimeout };
  t.mock.method(globalThis, "fetch", async (_, opts) => {
    sent.push(JSON.parse(opts.body));
    return {ok: true, json: async () => ({ok: true})};
  });
  t.after(() => {
    selectBridgeRoom();
    if (oldSource) globalThis.EventSource = oldSource;
    else delete globalThis.EventSource;
    delete globalThis.window;
  });
  selectBridgeRoom("room");
  const throttle = new PresenceThrottle();
  const close = subscribeRustEvents(() => {}, undefined, () => throttle.heartbeat());
  const ping = () => stream.dispatchEvent(new Event("presence_ping"));
  const move = x => throttle.post((seq, idle) =>
    broadcastRustPresence({session_id: "tab", seq, idle, world_x: x}));
  ping();
  move(1);
  now = 100;
  ping(); // Already sent a live position.
  now = 1000;
  ping();
  now = 1010;
  move(2);
  now = 2000;
  ping(); // A pending move takes priority even if its timer is delayed.
  throttle.cancel();
  ping();
  move(3);
  close();
  now = 3000;
  ping();
  assert.deepEqual(sent.map(p => [p.seq, p.world_x, p.idle]), [[1,1,false],[2,1,true],[3,3,false]]);
  assert.ok(sent.every(p => p.fast_heartbeat && p.session_id === "tab" && p.room_token === "room"));
});

test("scroll sync accepts small movements and retries after the local scroll guard", () => {
  const first = scrollPresence(cursor);
  const next = {...first, scrollRatio: first.scrollRatio + 0.0001};
  assert.ok(shouldSyncScroll(undefined, first, undefined, 1));
  assert.ok(!shouldSyncScroll(first, first, undefined, 1000));
  assert.ok(!shouldSyncScroll(first, next, 800, 1100));
  assert.ok(shouldSyncScroll(first, next, 800, 1250));
  assert.ok(shouldSyncScroll(first, {...first, widgetId: "second"}, undefined, 2000));
});
