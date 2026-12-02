#!/usr/bin/env python3
"""编译一个 Rust main.rs，跑 hard_algo 题目全部 .in/.out，报告通过率。

用法：
    python experiments/hard_algo/run.py --problem triples --candidate path/to/main.rs
    python experiments/hard_algo/run.py --problem triples --candidate ... --max-n 2000
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def compile_candidate(candidate: Path, exe: Path) -> tuple[bool, str]:
    result = subprocess.run(
        ["rustc", "--edition", "2021", "-O", str(candidate), "-o", str(exe)],
        capture_output=True,
        text=True,
        timeout=120,
    )
    return result.returncode == 0, (result.stdout + result.stderr).strip()


def run_case(exe: Path, case_in: Path, timeout: float) -> tuple[str, str]:
    try:
        with case_in.open("rb") as handle:
            result = subprocess.run(
                [str(exe)],
                stdin=handle,
                capture_output=True,
                timeout=timeout,
            )
    except subprocess.TimeoutExpired:
        return "TIMEOUT", ""
    if result.returncode != 0:
        return f"RUNTIME_ERROR({result.returncode})", result.stderr.decode("utf-8", "replace")
    return "OK", result.stdout.decode("utf-8", "replace")


def case_n(case_in: Path) -> int | None:
    try:
        first = case_in.read_text(encoding="utf-8").splitlines()[0]
        return int(first.split()[0])
    except (ValueError, IndexError):
        return None


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--problem", default="triples")
    parser.add_argument("--candidate", required=True)
    parser.add_argument("--timeout", type=float, default=5.0)
    parser.add_argument("--data", default=None, help="测试数据目录")
    parser.add_argument("--max-n", type=int, default=None, help="只跑 N <= max_n 的测试点")
    args = parser.parse_args()

    candidate = Path(args.candidate).resolve()
    data_dir = Path(args.data) if args.data else HERE / args.problem / "data"
    if not data_dir.is_dir():
        print(f"找不到测试数据目录：{data_dir}", file=sys.stderr)
        return 2

    exe = candidate.with_suffix(".exe")
    ok, log = compile_candidate(candidate, exe)
    if not ok:
        print("COMPILE_ERROR")
        print(log)
        return 1

    cases = sorted(data_dir.glob("*.in"))
    if args.max_n is not None:
        cases = [case for case in cases if (case_n(case) is None or case_n(case) <= args.max_n)]

    passed = 0
    failures: list[str] = []
    for case_in in cases:
        case_out = case_in.with_suffix(".out")
        status, got = run_case(exe, case_in, args.timeout)
        expected = case_out.read_text(encoding="utf-8").strip()
        if status == "OK" and got.strip() == expected:
            passed += 1
        else:
            failures.append(f"{case_in.stem}: {status} got={got.strip()[:80]!r} expected={expected[:80]!r}")

    print(f"passed {passed}/{len(cases)}")
    for line in failures[:12]:
        print("  FAIL", line)
    if len(failures) > 12:
        print(f"  ... 还有 {len(failures) - 12} 个失败")
    return 0 if passed == len(cases) else 1


if __name__ == "__main__":
    raise SystemExit(main())
