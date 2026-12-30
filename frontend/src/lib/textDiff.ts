function splitsPair(text: string, pos: number): boolean {
  const left = text.charCodeAt(pos - 1);
  const right = text.charCodeAt(pos);
  return left >= 0xd800 && left <= 0xdbff && right >= 0xdc00 && right <= 0xdfff;
}

/** One contiguous change, with UTF-16 offsets as used by String.slice and CodeMirror. */
export function textDiff(before: string, after: string) {
  if (before === after) return null;

  let from = 0;
  let to = before.length;
  let end = after.length;
  while (from < to && from < end && before.charCodeAt(from) === after.charCodeAt(from)) from++;
  if (splitsPair(before, from) || splitsPair(after, from)) from--;

  while (to > from && end > from && before.charCodeAt(to - 1) === after.charCodeAt(end - 1)) {
    to--;
    end--;
  }
  if (splitsPair(before, to) || splitsPair(after, end)) {
    to++;
    end++;
  }
  return { from, to, insert: after.slice(from, end) };
}
