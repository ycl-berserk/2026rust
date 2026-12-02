#!/usr/bin/env python3
"""从 IOI 2025 tests.zip 提取 obstacles 的测试点，转成标准 stdin/stdout。

原始 .in：
    <input_secret>
    N M
    T[0..N-1]
    H[0..M-1]
    Q
    L R S D   (Q 行)

原始 .out：
    <output_secret>
    OK
    0/1       (Q 行)

转换后：
    .in  = N M / T / H / Q / Q 行查询
    .out = Q 行 0/1
"""

from __future__ import annotations

import argparse
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
TASK = "obstacles"


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--zip", required=True)
    parser.add_argument("--out", default=str(HERE / TASK / "data"))
    args = parser.parse_args()

    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)
    archive = zipfile.ZipFile(args.zip)
    prefix = f"{TASK}/tests/"

    count = 0
    skipped = 0
    for name in archive.namelist():
        if not (name.startswith(prefix) and name.endswith(".in")):
            continue
        stem = name[:-3]
        try:
            raw_in = archive.read(name).decode("utf-8")
            raw_out = archive.read(stem + ".out").decode("utf-8")
        except KeyError:
            skipped += 1
            continue

        try:
            tokens = raw_in.split()
            index = 0
            _secret = tokens[index]
            index += 1
            n = int(tokens[index])
            m = int(tokens[index + 1])
            index += 2
            t = tokens[index : index + n]
            index += n
            h = tokens[index : index + m]
            index += m
            q = int(tokens[index])
            index += 1
            queries = tokens[index : index + 4 * q]
            if len(queries) != 4 * q:
                raise ValueError("query token count")

            out_tokens = raw_out.split()
            if len(out_tokens) < 2 + q or out_tokens[1] != "OK":
                raise ValueError("bad output")
            answers = out_tokens[2 : 2 + q]
            if len(answers) != q:
                raise ValueError("answer count")
        except (ValueError, IndexError):
            skipped += 1
            continue

        case = Path(name).name[:-3]
        lines = [f"{n} {m}", " ".join(t), " ".join(h), str(q)]
        for i in range(q):
            lines.append(" ".join(queries[4 * i : 4 * i + 4]))
        (out_dir / f"{case}.in").write_text("\n".join(lines) + "\n", encoding="utf-8")
        (out_dir / f"{case}.out").write_text("\n".join(answers) + "\n", encoding="utf-8")
        count += 1

    print(f"wrote {count} cases to {out_dir} (skipped {skipped})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
