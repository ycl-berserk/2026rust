import type { TerminalLine } from "../types/workspace";

// For peers without a raw PTY stream. A row is addressable only when we
// know it didn't wrap. Count non-ASCII characters conservatively.
function fits(text: string, cols: number) {
  if (text.length > cols) return false;
  let width = 0;
  for (const ch of text) {
    const c = ch.charCodeAt(0);
    if (c < 32 || (c >= 127 && c < 160)) return false;
    width += c < 127 ? 1 : 2;
  }
  return width <= cols;
}

export class TerminalScreen {
  private lines: readonly TerminalLine[] = [];
  private rows = 0;
  private cols = 0;
  private addressable = false;

  // The cursor is left at the end of the last line, as with a plain CRLF
  // replay. Queue resets in the same write stream so earlier writes cannot
  // race a resize or the transition from a snapshot to raw output.
  update(lines: readonly TerminalLine[], rows: number, cols: number): string {
    const prior = this.lines;
    const resized = this.rows !== rows || this.cols !== cols;
    this.lines = lines;
    this.rows = rows;
    this.cols = cols;
    const last = lines.length - 1;
    const top = Math.max(0, lines.length - rows);
    const repaint = () => {
      this.addressable = lines.every(line => fits(line.text, cols));
      return (prior.length ? "\x1bc" : "") + lines.map(line => line.text).join("\r\n");
    };
    if (resized || !prior.length || !lines.length) return repaint();

    let first = 0;
    while (first < prior.length && first < lines.length && prior[first].text === lines[first].text) first++;
    if (first === prior.length && first === lines.length) return "";

    const oldLast = prior.length - 1;
    if (last >= oldLast && first >= oldLast && lines[oldLast].text.startsWith(prior[oldLast].text)) {
      let suffix = lines[oldLast].text.slice(prior[oldLast].text.length);
      for (let i = oldLast; i <= last; i++) {
        if (!fits(lines[i].text, cols)) this.addressable = false;
        if (i !== oldLast) suffix += "\r\n" + lines[i].text;
      }
      return suffix;
    }
    // Cannot address scrollback with CUP. Rebuild when a wrapped line, a
    // changed scrollback row or a shift in the viewport makes it necessary.
    if (!this.addressable || first < top || top !== Math.max(0, prior.length - rows)) return repaint();

    // Moving the viewport up by a few lines is the common log-tail case.
    // Delete rows in place (DL) to avoid creating artificial scrollback.
    if (first === 0 && last === oldLast) {
      const limit = Math.min(8, Math.floor(lines.length / 2));
      for (let shift = 1; shift <= limit; shift++) {
        const retained = lines.length - shift;
        let i = 0;
        while (i < retained && prior[i + shift].text === lines[i].text) i++;
        if (i !== retained) continue;
        const tail = lines.slice(retained);
        if (tail.some(line => !fits(line.text, cols))) return repaint();
        return "\x1b[H\x1b[" + shift + "M\x1b[" + (retained + 1) + ";1H" +
          tail.map(line => line.text).join("\r\n");
      }
    }

    // DECRC clamps a pending wrap at column cols back to cols - 1. Replay
    // just the last row in that case so the next appended byte still wraps.
    const keepCursor = last === oldLast && lines[last].text === prior[last].text &&
      fits(lines[last].text, cols - 1);
    const move = (i: number) => "\x1b[" + (i - top + 1) + ";1H";
    let output = keepCursor ? "\x1b7" : "";
    if (last < oldLast) output += move(last + 1) + "\x1b[J";
    for (let i = Math.min(first, last); i <= last; i++) {
      if (lines[i].text === prior[i]?.text && (i !== last || keepCursor)) continue;
      if (!fits(lines[i].text, cols)) return repaint();
      output += move(i) + "\x1b[2K" + lines[i].text;
    }
    return output + (keepCursor ? "\x1b8" : "");
  }
}
