import assert from "node:assert/strict";
import { test } from "node:test";
import { DrawingQueue } from "./drawingQueue.ts";

test("undo waits for the stroke and a new stroke waits for clear before save", async () => {
  const events = [];
  const queue = new DrawingQueue(() => assert.fail("unexpected write failure"));
  const first = Promise.withResolvers();
  queue.submit(async () => { events.push("start"); await first.promise; events.push("draw"); return {}; });
  for (const name of ["undo", "clear", "new"]) {
    queue.submit(async () => { events.push(name); return true; });
  }
  const saved = queue.flush().then(ok => { events.push("saved"); return ok; });
  await Promise.resolve();
  assert.deepEqual(events, ["start"]);
  assert.equal(queue.hasPending, true);
  first.resolve();
  assert.equal(await saved, true);
  assert.deepEqual(events, ["start", "draw", "undo", "clear", "new", "saved"]);
  assert.equal(queue.hasPending, false);
});

test("a late acknowledgement cannot dispatch an old clear into a different room", async () => {
  const events = [];
  const queue = new DrawingQueue(() => events.push("failure"));
  const first = Promise.withResolvers();
  const drawn = queue.submit(() => first.promise);
  const cleared = queue.submit(async () => { events.push("clear"); return true; });
  await Promise.resolve();
  queue.close();
  first.resolve(true);
  assert.equal(await drawn, false);
  assert.equal(await cleared, false);
  assert.equal(await queue.flush(), false);
  assert.deepEqual(events, []);
});

test("failed drawing writes report once after later writes and block saved status", async () => {
  const events = [];
  const queue = new DrawingQueue(() => events.push("resync"));
  const clear = queue.submit(async () => false);
  queue.submit(async () => { throw new Error("disconnected"); });
  queue.submit(async () => { events.push("draw"); return true; });
  assert.equal(await clear, false);
  assert.equal(await queue.flush(), false);
  assert.deepEqual(events, ["draw", "resync"]);
});
