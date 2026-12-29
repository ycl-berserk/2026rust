import assert from "node:assert/strict";
import { test } from "node:test";
import { createHash } from "node:crypto";
import { fetchFullState, saveLocalFile, selectBridgeRoom, subscribeRustEvents, upsertRustWidget, upsertCanvasStroke } from "./bridge.ts";

test("create and stroke acknowledgments need no echoed image or control points", async t => {
  selectBridgeRoom("room");
  t.after(() => selectBridgeRoom());
  const revision = {updated_ts:3,updated_by:"a"};
  const requests = [];
  t.mock.method(globalThis,"fetch", async url => {
    const {pathname,search} = new URL(url);
    requests.push(pathname + search);
    return {ok:true, json:async () => pathname.includes("stroke") ? {id:"stroke"} : revision};
  });
  const kind = {Image:{data_url:"x".repeat(30000),pins:[]}};
  assert.deepEqual(await upsertRustWidget({id:"w",create_only:true,kind}), {...revision,kind});
  assert.deepEqual(await upsertCanvasStroke({id:"stroke",points:[]}), {id:"stroke"});
  assert.deepEqual(requests,["/api/widget/upsert?ack=1","/api/canvas/stroke/upsert?ack=1"]);
});

test("the event stream uses the subscription reserved by the initial room fetch", async t => {
  const previous = globalThis.EventSource;
  const urls = [];
  globalThis.EventSource = class {
    constructor(url) { urls.push(new URL(url)); }
    close() {}
  };
  t.after(() => {
    if (previous) globalThis.EventSource = previous;
    else delete globalThis.EventSource;
  });
  t.mock.method(globalThis, "fetch", async url => {
    urls.push(new URL(url));
    return {ok: true, json: async () => ({event_ticket: "ticket"})};
  });
  globalThis.window = {location: new URL("http://localhost/"), setTimeout, clearTimeout};
  t.after(() => {delete globalThis.window;});
  const full = await fetchFullState();
  subscribeRustEvents(() => {}, undefined, undefined, full.event_ticket)();
  subscribeRustEvents(() => {})();
  assert.deepEqual(urls.map(u => u.pathname + u.search),
    ["/api/state?subscribe=1", "/api/events?ticket=ticket", "/api/events"]);
});

test("large mounted saves transmit a verified splice and never retry a conflict with full content", async t => {
  const before = "🦀\n" + "文".repeat(30000);
  const after = before.slice(0, 70) + "追加" + before.slice(70);
  const file = {isLocalOwner:true,path:"doc.md",roomPath:"doc.md",savedSnapshot:before};
  const requests = [];
  t.mock.method(globalThis,"fetch",async (_,opts) => {
    requests.push(JSON.parse(opts.body));
    return {ok:false,status:409};
  });
  t.after(() => selectBridgeRoom());
  selectBridgeRoom("room",true);
  assert.equal((await saveLocalFile(file,after)).ok,false);
  assert.equal(requests.length,1);
  assert.ok(JSON.stringify(requests[0]).length < 512);
  const digest = s => createHash("sha256").update(s).digest("hex");
  assert.deepEqual(requests[0].delta,{
    expected_sha256:digest(before),result_sha256:digest(after),
    patch:{from:70,to:70,insert:"追加"},
  });
  selectBridgeRoom("room");
  await saveLocalFile(file,after);
  assert.equal(requests[1].expected_content,before);
  assert.equal(requests[1].content,after);
});
