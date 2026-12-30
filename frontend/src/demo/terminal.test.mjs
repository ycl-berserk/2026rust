import assert from "node:assert/strict";
import { test } from "node:test";
import { stripVTControlCharacters as plain } from "node:util";
import { DemoTerminal } from "./terminal.ts";

test("the initial prompt and replay use the published denoise example", () => {
  const term = new DemoTerminal();
  const initial = term.history;
  assert.match(plain(initial), /模拟终端.*help/);
  const run = term.write("python compare.py\r");
  assert.match(plain(initial), /\$ ls\r\ncompare.py  denoise.py  notes.md/);
  assert.equal(term.history, initial + run);
  assert.deepEqual(plain(run).split("\r\n"), [
    "python compare.py", "sigma=25  seed=42  RGB", "Input        20.69 dB",
    "v1 Gaussian  24.39 dB", "v2 Bilateral 27.16 dB", "$ ",
  ]);
});

test("xterm accepts batched commands and split CRLF without an extra prompt", () => {
  const term = new DemoTerminal();
  assert.match(plain(term.write("help\r")), /不执行代码/);
  assert.equal(plain(term.write("\npwd\r\nls\n")),
    "pwd\r\n/examples/denoise\r\n$ ls\r\ncompare.py  denoise.py  notes.md\r\n$ ");
});

test("up and down navigate history, preserve a draft and ignore unrelated cursor keys", () => {
  const term = new DemoTerminal();
  term.write("pwd\recho 草稿");
  assert.equal(term.write("\x1b["), "");
  assert.ok(plain(term.write("A")).endsWith("$ pwd"));
  assert.ok(plain(term.write("\x1bOA")).endsWith("$ ls"));
  assert.ok(plain(term.write("\x1b[B\x1b[B")).endsWith("$ echo 草稿"));
  assert.equal(term.write("\x1b[C"), "");
  assert.equal(plain(term.write("\r")), "\r\n草稿\r\n$ ");
});

test("erase a Unicode character, cancel the input, clear the screen and exit", () => {
  const term = new DemoTerminal();
  assert.ok(plain(term.write("echo 翠鸟🐦\x7f\b鸟\r")).endsWith("\r\n翠鸟\r\n$ "));
  assert.ok(plain(term.write("exit\x03")).endsWith("^C\r\n$ "));
  assert.equal(term.closed, false);
  assert.match(term.write("clear\r"), /\x1b\[2J/);
  assert.equal(plain(term.history), "$ ");
  assert.equal(plain(term.write("exit\rpwd\r")), "exit\r\n模拟终端已退出。\r\n");
  assert.equal(term.closed, true);
  const final = term.history;
  assert.equal(term.write("help\r"), "");
  assert.equal(term.history, final);
});

test("cat reads current canvas text only and cannot inject terminal control sequences", () => {
  const reads = [];
  let note = "第一行\n第二行";
  const term = new DemoTerminal(name => {
    reads.push(name);
    return name === "notes.md" ? note : "def denoise():\n    pass";
  });
  assert.match(term.write("cat notes.md\r"), /第一行\r\n第二行/);
  note = "\x1b[2J新笔记\x07";
  const revised = term.write("cat notes.md\r");
  assert.match(revised, /新笔记/);
  assert.doesNotMatch(revised, /\x1b\[2J|\x07/);
  assert.match(term.write("cat denoise.py\r"), /def denoise/);
  assert.match(term.write("cat other.txt\r"), /不支持/);
  assert.match(term.write("python compare.py && pwd\r"), /不支持/);
  assert.ok(plain(term.write("echo $(pwd)\r")).endsWith("\r\n$(pwd)\r\n$ "));
  assert.deepEqual(reads, ["notes.md", "notes.md", "denoise.py"]);
});
