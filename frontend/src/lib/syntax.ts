export interface CodeToken {
  text: string;
  kind: "plain" | "keyword" | "type" | "fn" | "string" | "number" | "comment" | "macro" | "punct";
}

const KEYWORDS = new Set([
  "pub",
  "fn",
  "let",
  "mut",
  "const",
  "struct",
  "enum",
  "impl",
  "trait",
  "for",
  "in",
  "if",
  "else",
  "match",
  "return",
  "use",
  "mod",
  "async",
  "await",
  "where",
  "self",
  "Self",
  "true",
  "false",
  "import",
  "export",
  "from",
  "interface",
  "type",
  "def",
  "class",
  "None",
  "True",
  "False",
]);

const TYPES = new Set([
  "Doc",
  "Update",
  "SyncOp",
  "RoomState",
  "Widget",
  "Uuid",
  "String",
  "Vec",
  "Option",
  "Result",
  "HashMap",
  "Arc",
  "u8",
  "u16",
  "u32",
  "u64",
  "i64",
  "usize",
  "bool",
  "str",
]);

export function tokenizeCodeLine(line: string): CodeToken[] {
  const tokens: CodeToken[] = [];
  let i = 0;

  while (i < line.length) {
    // Line comment
    if (line.slice(i, i + 2) === "//" || (line[i] === "#" && (i === 0 || line[i - 1] === " "))) {
      tokens.push({ text: line.slice(i), kind: "comment" });
      break;
    }

    // String literal
    if (line[i] === '"' || line[i] === "'") {
      const quote = line[i];
      let j = i + 1;
      while (j < line.length && line[j] !== quote) {
        if (line[j] === "\\") j++;
        j++;
      }
      j = Math.min(j + 1, line.length);
      tokens.push({ text: line.slice(i, j), kind: "string" });
      i = j;
      continue;
    }

    // Number
    if (/\d/.test(line[i]) && (i === 0 || !/[a-zA-Z_]/.test(line[i - 1]))) {
      let j = i + 1;
      while (j < line.length && /[\d._xXa-fA-F]/.test(line[j])) j++;
      tokens.push({ text: line.slice(i, j), kind: "number" });
      i = j;
      continue;
    }

    // Identifier / keyword / type / fn call
    if (/[a-zA-Z_]/.test(line[i])) {
      let j = i + 1;
      while (j < line.length && /[a-zA-Z0-9_]/.test(line[j])) j++;
      const word = line.slice(i, j);
      if (line[j] === "!") {
        tokens.push({ text: word + "!", kind: "macro" });
        i = j + 1;
        continue;
      }
      if (KEYWORDS.has(word)) {
        tokens.push({ text: word, kind: "keyword" });
      } else if (TYPES.has(word) || /^[A-Z][a-zA-Z0-9]*$/.test(word)) {
        tokens.push({ text: word, kind: "type" });
      } else if (line[j] === "(") {
        tokens.push({ text: word, kind: "fn" });
      } else {
        tokens.push({ text: word, kind: "plain" });
      }
      i = j;
      continue;
    }

    // Punctuation or whitespace
    if (/[&*:=<>()[\]{};.,+-]/.test(line[i])) {
      tokens.push({ text: line[i], kind: "punct" });
      i++;
      continue;
    }

    let j = i + 1;
    while (j < line.length && /\s/.test(line[j])) j++;
    tokens.push({ text: line.slice(i, j), kind: "plain" });
    i = j;
  }

  return tokens;
}

export interface DiffLine {
  type: "same" | "added" | "removed";
  text: string;
}

/** Simple line-level diff for the "Diff & Save" preview popover */
export function computeSimpleDiff(before: string, after: string): DiffLine[] {
  const a = before.split("\n");
  const b = after.split("\n");
  const max = Math.max(a.length, b.length);
  const out: DiffLine[] = [];

  for (let i = 0; i < max; i++) {
    const left = a[i];
    const right = b[i];
    if (left === right && left !== undefined) {
      out.push({ type: "same", text: left });
    } else {
      if (left !== undefined) out.push({ type: "removed", text: left });
      if (right !== undefined) out.push({ type: "added", text: right });
    }
  }
  return out;
}
