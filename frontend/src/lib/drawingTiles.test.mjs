import assert from "node:assert/strict";
import { test } from "node:test";
import { DrawingTiles, pixelKey } from "./drawingTiles.ts";

const camera = {x: 0, y: 0, zoom: 1};
const color = {r: 0, g: 20, b: 40};
const pixel = (x, y) => ({x, y, color});
const dot = (id, x, y, updated_ts = 1, updated_by = "a") =>
  ({id, color, width10: 50, updated_ts, updated_by, points: [{x10: x*10, y10: y*10}]});
const covers = (patch, x, y) => patch.rects.some(([l,t,w,h]) => l <= x && x < l+w && t <= y && y < t+h);

test("stroke replacement repaints old and new footprints only, maintaining paint order", () => {
  const tiles = new DrawingTiles();
  const px = pixel(8,8);
  const strokes = new Map([["a",dot("a",32,32)],["mid",dot("mid",400,32)],["b",dot("b",800,32)]]);
  tiles.reset(new Map([[pixelKey(px.x,px.y),px]]), strokes);
  strokes.set("a", dot("a",800,32));
  tiles.update({strokeIds: ["a"]}, strokes);
  const patch = tiles.consume(camera,1000,600,1);
  assert.ok(covers(patch,32,32) && covers(patch,800,32) && !covers(patch,400,32));
  assert.deepEqual(patch.pixels,[px]);
  assert.deepEqual(patch.strokes.map(s => s.id),["a","b"]);
  strokes.set("a", dot("a",800,32,1));
  tiles.update({strokeIds:["a"]}, strokes);
  assert.equal(tiles.hasDamage, false);
  strokes.delete("a");
  tiles.update({strokeIds:["a"]}, strokes);
  assert.deepEqual(tiles.consume(camera,1000,600,1).strokes.map(s => s.id), ["b"]);
});

test("camera queries cache visible buckets, drop offscreen ink and refresh on edits", () => {
  const tiles = new DrawingTiles();
  const pixels = new Map();
  const strokes = new Map();
  for (let i = 0; i < 500; i++) {
    const p = pixel(i * 100, 5);
    pixels.set(pixelKey(p.x,p.y), p);
    strokes.set(String(i),dot(String(i), i * 400, 10));
  }
  tiles.reset(pixels,strokes);
  const near = tiles.viewport({x:1,y:1,zoom:1},200,100);
  assert.deepEqual(near.strokes.map(s => s.id),["0"]);
  assert.deepEqual(near.pixels,[pixel(0,5)]);
  assert.equal(tiles.viewport({x:2,y:2,zoom:1},200,100),near);
  const moved = {x:-7999,y:0,zoom:2};
  const far = tiles.viewport(moved,200,100);
  assert.deepEqual(far.strokes.map(s => s.id),["10"]);
  assert.deepEqual(far.pixels,[pixel(1000,5)]);
  strokes.delete("10");
  tiles.update({strokeIds:["10"]},strokes);
  assert.deepEqual(tiles.viewport(moved,200,100).strokes,[]);
  assert.equal(tiles.viewport(camera,1e6,1e6).strokes.length,499);
});

test("out-of-order ink and an optimistic timestamp correction use the same stack as a snapshot", () => {
  const tiles = new DrawingTiles();
  const strokes = new Map();
  for (const s of [dot("a",40,40,900),dot("b",40,40,2,"b"),dot("c",40,40,2),dot("d",40,40,2)]) {
    strokes.set(s.id,s);
    tiles.update({strokeIds:[s.id]},strokes);
  }
  assert.deepEqual(tiles.consume(camera,300,200,1).strokes.map(s=>s.id),["c","d","b","a"]);
  strokes.set("a",dot("a",40,40,2));
  tiles.update({strokeIds:["a"]},strokes);
  assert.ok(tiles.hasDamage);
  assert.deepEqual(tiles.consume(camera,300,200,1).strokes.map(s=>s.id),["a","c","d","b"]);
  strokes.set("a",dot("a",40,40,1));
  tiles.update({strokeIds:["a"]},strokes);
  assert.equal(tiles.hasDamage,false);
  for (let i = 0; i < 130; i++) strokes.set(String(i),dot(String(i),5000,5000));
  tiles.reset(new Map(), strokes);
  assert.deepEqual(tiles.viewport(camera,300,200).strokes.map(s=>s.id),["a","c","d","b"]);
});

test("an erased pixel redraws neighboring pixels and crossing ink once across fractional tile boundaries", () => {
  const tiles = new DrawingTiles();
  const crossing = dot("stroke",-24,0);
  crossing.points.push({x10: 200, y10: 20});
  const strokes = new Map([["stroke",crossing]]);
  const left = pixel(-1,0);
  const right = pixel(0,0);
  tiles.reset(new Map([["-1,0", left],["0,0",right]]), strokes);
  for (const zoom of [0.2, 1, 2.95]) {
    for (const dpr of [0.5, 1.25, 2]) {
      const camera = {x: 313.2, y: 203.8, zoom};
      tiles.update({pixels:[{...right,color:null}]}, strokes);
      const patch = tiles.consume(camera, 1600, 1200, dpr);
      assert.deepEqual(patch.pixels,[left]);
      assert.deepEqual(patch.strokes,[crossing]);
      assert.ok(patch.rects.every(r => r.every(Number.isInteger)));
      assert.ok(covers(patch, camera.x*dpr, camera.y*dpr));
      tiles.update({pixels:[right]}, strokes);
      assert.deepEqual(tiles.consume(camera,1600,1200,dpr).pixels,[left,right]);
    }
  }
});

test("offscreen changes stay indexed and large world strokes use bounded fallback", () => {
  const tiles = new DrawingTiles();
  const strokes = new Map([["far", dot("far",-4000,-4000)]]);
  tiles.update({strokeIds:["far"]}, strokes);
  assert.deepEqual(tiles.consume(camera,1000,800,1).rects,[]);
  tiles.update({pixels:[pixel(-1000,-1000)]},strokes);
  const moved = {x:4100, y:4100, zoom:1};
  assert.deepEqual(tiles.consume(moved,1000,800,1).strokes,[strokes.get("far")]);
  const giant = dot("giant",-1e8,-1e8);
  giant.points.push({x10:1e9, y10:1e9});
  strokes.set("giant",giant);
  tiles.update({strokeIds:["giant"]},strokes);
  assert.equal(tiles.consume(camera,1000,800,1),null);
  tiles.update({pixels:[pixel(4,4)]},strokes);
  assert.deepEqual(tiles.consume(camera,1000,800,1).strokes,[giant]);
  tiles.reset(new Map(),new Map());
  assert.equal(tiles.hasDamage,false);
});
