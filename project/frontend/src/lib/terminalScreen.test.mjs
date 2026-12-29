import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { test } from "node:test";
import { TerminalScreen } from "./terminalScreen.ts";

const { Terminal } = createRequire(import.meta.url)("@xterm/xterm");

function renderer(t, rows = 6, cols = 32) {
  const terminal = new Terminal({ rows, cols });
  const reference = new Terminal({ rows, cols });
  t.after(() => { terminal.dispose(); reference.dispose(); });
  const screen = new TerminalScreen();
  const write = (term, bytes) => bytes && new Promise(resolve => term.write(bytes, resolve));
  const snapshot = term => {
    const { active } = term.buffer;
    const lines = Array.from({length: active.length}, (_, i) => active.getLine(i).translateToString(true));
    return {lines, x: active.cursorX, y: active.cursorY};
  };
  return async (lines, newCols = terminal.cols) => {
    if (newCols !== terminal.cols) {
      terminal.resize(newCols, rows);
      reference.resize(newCols, rows);
    }
    const update = screen.update(lines.map((text, id) => ({text, id})), rows, newCols);
    reference.reset();
    await Promise.all([write(terminal, update), write(reference, lines.join("\r\n"))]);
    assert.deepEqual(snapshot(terminal), snapshot(reference));
    return update;
  };
}

test("terminal fallback patches individual rows, appends only new text and skips identical frames", async t => {
  const render = renderer(t);
  await render(["header", "unchanged", "result", "tail"]);
  const patch = await render(["header", "unchanged", "中文", "tail"]);
  assert.ok(!patch.includes("header") && !patch.includes("tail") && !patch.includes("\x1bc"));
  assert.equal(await render(["header", "unchanged", "中文", "tail!"]), "!");
  assert.equal(await render(["header", "unchanged", "中文", "tail!"]), "");
  assert.equal(await render(["header", "unchanged", "中文", "tail!", "done"]), "\r\ndone");
  await render(["header", "new", "中文"]);
  await render(["header", "new"]);
  await render([]);
});

test("fallback cursor positioning survives scrollback, wrapping and resize", async t => {
  const render = renderer(t, 4, 16);
  await render(["row","0123456789abcdef"]);
  await render(["changed","0123456789abcdef"]);
  await render(["changed","0123456789abcdefg"]);
  await render(["a","b","c","d","e"]);
  const patch = await render(["a","b","c","D","e"]);
  assert.ok(!patch.includes("\x1bc"));
  await render(["A","b","c","D","e"]);
  await render(["A","b","c","D","e","line that wraps onto two lines"]);
  await render(["A","b","c","D","e","short"]);
  await render(["resize", "new"], 30);
  await render(["resize", "new", "line"]);
});

test("scrolling reuses retained terminal rows, including Unicode and the bottom margin", async t => {
  const render = renderer(t, 5, 24);
  await render(["a", "中文", "long unchanged row", "d", "e"]);
  const one = await render(["中文", "long unchanged row", "d", "e", "f"]);
  assert.ok(one.includes("\x1b[1M") && !one.includes("long unchanged row"));
  const two = await render(["d", "e", "f", "g", "末行"]);
  assert.ok(two.includes("\x1b[2M"));
  assert.equal(await render(["d", "e", "f", "g", "末行!"]), "!");
  await render(["d", "e", "f"]);
  await render(["e", "f", "new"]);
});
