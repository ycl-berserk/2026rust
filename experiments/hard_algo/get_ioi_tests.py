#!/usr/bin/env python3
"""从 IOI 2025 tests.zip 里提取 triples 的 Part I 测试点，转成标准 stdin/stdout。

用法：
    python experiments/hard_algo/get_ioi_tests.py --zip <ioi2025tests.zip>

输出：
    experiments/hard_algo/triples/data/<case>.in
    experiments/hard_algo/triples/data/<case>.out

原始 .in 格式（IOI 私有格式）：
    <input_secret>
    <part>
    <N>
    H[0] H[1] ... H[N-1]
原始 .out：
    <output_secret>
    OK
    <T>

转换后：
    .in  = N 换行 H...
    .out = T 换行
"""

from __future__ import annotations

import argparse
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
TASK = "triples"


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--zip", required=True, help="ioi2025tests.zip 路径")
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

        lines = raw_in.splitlines()
        if len(lines) < 3:
            skipped += 1
            continue
        part = lines[1].strip()
        if part != "1":
            skipped += 1
            continue

        n = int(lines[2].strip())
        heights = " ".join(lines[3:]).split()
        if len(heights) != n:
            skipped += 1
            continue

        out_lines = raw_out.splitlines()
        if len(out_lines) < 3 or out_lines[1].strip() != "OK":
            skipped += 1
            continue
        expected = out_lines[2].strip()

        case = Path(name).name[:-3]
        (out_dir / f"{case}.in").write_text(
            f"{n}\n{' '.join(heights)}\n", encoding="utf-8"
        )
        (out_dir / f"{case}.out").write_text(f"{expected}\n", encoding="utf-8")
        count += 1

    print(f"wrote {count} part-I cases to {out_dir} (skipped {skipped})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
