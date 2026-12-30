const prompt = "\x1b[1;36m$\x1b[0m ";
const clear = "\x1b[2J\x1b[3J\x1b[H";
const files = "compare.py  denoise.py  notes.md";
const compare = "python compare.py";
const scores = [
  "sigma=25  seed=42  RGB",
  "Input        20.69 dB",
  "v1 Gaussian  24.39 dB",
  "v2 Bilateral \x1b[1;32m27.16 dB\x1b[0m",
].join("\r\n");
const help = [
  "模拟终端 · 只展示示例结果，不执行代码",
  "python compare.py   回放去噪对比",
  "cat denoise.py      查看画布代码",
  "cat notes.md        查看画布笔记",
  "ls   pwd   echo   clear   exit",
  "↑ ↓  历史命令    Ctrl+C  取消输入",
].join("\r\n");

// Only the two canvas documents are readable. Keep their text out of the ANSI parser.
function plainText(text: string) {
  return text.replace(/\r\n?/g, "\n")
    .replace(/[\x00-\x08\x0b-\x1f\x7f-\x9f]/g, "")
    .replace(/\n/g, "\r\n");
}

/** A per-window transcript and a small, fixed command vocabulary for the browser demo. */
export class DemoTerminal {
  private transcript = "\x1b[36m模拟终端\x1b[0m · 输入 help 查看命令\r\n"
    + prompt + "ls\r\n" + files + "\r\n" + prompt;
  private readonly readFile?: (name: string) => string | undefined;
  private readonly commands = ["ls"];
  private index = this.commands.length;
  private draft = "";
  private line = "";
  private escape = "";
  private afterCR = false;
  closed = false;

  constructor(readFile?: (name: string) => string | undefined) {
    this.readFile = readFile;
  }

  get history(): string {
    return this.transcript;
  }

  private redraw() {
    return "\r\x1b[2K" + prompt + this.line;
  }

  private recall(direction: number) {
    if (this.index === this.commands.length) this.draft = this.line;
    this.index = Math.max(0, Math.min(this.commands.length, this.index + direction));
    this.line = this.commands[this.index] ?? this.draft;
    return this.redraw();
  }

  private submit(): string {
    const command = this.line.trim();
    this.line = "";
    if (command && command !== this.commands.at(-1)) {
      this.commands.push(command);
      if (this.commands.length > 50) this.commands.shift();
    }
    this.index = this.commands.length;
    if (!command) return "\r\n" + prompt;
    if (command === "clear") return clear + prompt;
    if (command === "exit") {
      this.closed = true;
      return "\r\n模拟终端已退出。\r\n";
    }

    let result: string;
    switch (command) {
      case "help": result = help; break;
      case "pwd": result = "/examples/denoise"; break;
      case "ls": result = files; break;
      case compare:
      case "python3 compare.py": result = scores; break;
      case "cat notes.md":
      case "cat denoise.py": {
        const name = command.slice(4);
        const text = this.readFile?.(name);
        result = text === undefined ? "画布上未找到 " + name : plainText(text);
        break;
      }
      default:
        result = /^echo(?: |$)/.test(command)
          ? command.slice(5)
          : "模拟终端不支持此命令。输入 help 查看可用命令。";
    }
    return "\r\n" + result + (result.endsWith("\r\n") ? "" : "\r\n") + prompt;
  }

  write(data: string): string {
    let output = "";
    for (const ch of data) {
      if (this.closed) break;
      const skipLF = this.afterCR && ch === "\n";
      this.afterCR = ch === "\r";
      if (skipLF) continue;

      // xterm can split a cursor sequence or a pasted CRLF across input events.
      if (ch === "\x1b") {
        this.escape = ch;
      } else if (this.escape && ch >= " ") {
        this.escape += ch;
        if (this.escape === "\x1b[" || this.escape === "\x1bO") continue;
        if (this.escape.length < 16 && /[0-9;?]/.test(ch)) continue;
        if (/^\x1b[\[O][AB]$/.test(this.escape)) output += this.recall(ch === "A" ? -1 : 1);
        this.escape = "";
      } else if (ch === "\r" || ch === "\n") {
        this.escape = "";
        output += this.submit();
      } else if (ch === "\x03" || ch === "\x15") {
        this.escape = this.line = "";
        this.index = this.commands.length;
        output += ch === "\x03" ? "^C\r\n" + prompt : this.redraw();
      } else if (ch === "\x0c") {
        output += clear + prompt + this.line;
      } else if (ch === "\x7f" || ch === "\b") {
        if (!this.line) continue;
        this.line = Array.from(this.line).slice(0, -1).join("");
        output += this.redraw();
      } else if (ch >= " " && !/[\x7f-\x9f]/.test(ch) && this.line.length < 1024) {
        this.line += ch;
        output += ch;
      }
    }
    this.transcript += output;
    const lastClear = output.lastIndexOf(clear);
    if (lastClear >= 0) this.transcript = output.slice(lastClear);
    if (this.transcript.length > 65536) {
      const start = this.transcript.indexOf("\r\n", this.transcript.length - 65536);
      this.transcript = start < 0 ? this.redraw() : this.transcript.slice(start + 2);
    }
    return output;
  }
}
