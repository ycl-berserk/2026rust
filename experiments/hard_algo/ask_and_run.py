#!/usr/bin/env python3
"""把 hard_algo 题面喂给基线模型，编译它写的 main.rs，跑真实测试点。

用法：
    $env:MIMO_API_KEY = "..."
    $env:MIMO_BASE_URL = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1"
    $env:MIMO_PROXY = "http://127.0.0.1:7897"
    python experiments/hard_algo/ask_and_run.py --problem triples --runs 1 --max-n 2000
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT_BASE = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1"
DEFAULT_MODEL = "mimo-v2.6-pro"


def extract_rust(text: str) -> str:
    blocks: list[tuple[str, str]] = []
    current: tuple[str, list[str]] | None = None
    for line in text.splitlines():
        stripped = line.strip()
        if current is None:
            if stripped.startswith("```"):
                current = (stripped[3:].strip().lower(), [])
        else:
            if stripped == "```":
                lang, body = current
                blocks.append((lang, "\n".join(body)))
                current = None
            else:
                current[1].append(line)
    if current is not None:
        lang, body = current
        blocks.append((lang, "\n".join(body)))

    rust_blocks = [body for lang, body in blocks if lang in ("rust", "rs")]
    if rust_blocks:
        return max(rust_blocks, key=len).strip() + "\n"
    if blocks:
        return max((body for _, body in blocks), key=len).strip() + "\n"
    return text.strip() + "\n"


def ask(
    prompt: str,
    base: str,
    model: str,
    key: str,
    proxy: str | None,
    max_tokens: int,
    http_timeout: float,
    thinking: str,
) -> str:
    body = {
        "model": model,
        "messages": [
            {"role": "system", "content": "你是 Rust 程序员，只输出一个完整的 main.rs。"},
            {"role": "user", "content": prompt},
        ],
        "temperature": 1,
        "thinking": {"type": thinking},
        "max_tokens": max_tokens,
    }
    data = json.dumps(body, ensure_ascii=False).encode("utf-8")
    req = urllib.request.Request(
        f"{base.rstrip('/')}/chat/completions",
        data=data,
        headers={"Authorization": f"Bearer {key}", "Content-Type": "application/json"},
    )
    if proxy:
        handlers = [urllib.request.ProxyHandler({"http": proxy, "https": proxy})]
    else:
        handlers = [urllib.request.ProxyHandler({})]
    opener = urllib.request.build_opener(*handlers)
    with opener.open(req, timeout=http_timeout) as response:
        value = json.loads(response.read().decode("utf-8"))
    content = value["choices"][0]["message"].get("content") or ""
    if not content.strip():
        raise RuntimeError(f"模型没有返回 content：{json.dumps(value)[:500]}")
    return content


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--problem", default="triples")
    parser.add_argument("--runs", type=int, default=1)
    parser.add_argument("--timeout", type=float, default=5.0)
    parser.add_argument("--http-timeout", type=float, default=180)
    parser.add_argument("--max-tokens", type=int, default=32768)
    parser.add_argument("--thinking", choices=["enabled", "disabled"], default="enabled")
    parser.add_argument("--statement", default="statement.md")
    parser.add_argument("--max-n", type=int, default=None)
    parser.add_argument("--model", default=os.environ.get("MIMO_MODEL", DEFAULT_MODEL))
    args = parser.parse_args()

    key = os.environ.get("MIMO_API_KEY", "").strip()
    if not key:
        print("请先设置 MIMO_API_KEY", file=sys.stderr)
        return 2
    base = os.environ.get("MIMO_BASE_URL", DEFAULT_BASE)
    proxy = os.environ.get("MIMO_PROXY") or None

    problem_dir = HERE / args.problem
    statement = (problem_dir / args.statement).read_text(encoding="utf-8")
    candidates = problem_dir / "candidates"
    candidates.mkdir(parents=True, exist_ok=True)

    stamp = time.strftime("%Y%m%d-%H%M%S")
    verdicts: list[str] = []
    for run in range(1, args.runs + 1):
        print(f"[run {run}/{args.runs}] 调用模型……", flush=True)
        reply = ask(
            statement,
            base,
            args.model,
            key,
            proxy,
            args.max_tokens,
            args.http_timeout,
            args.thinking,
        )
        code = extract_rust(reply)
        path = candidates / f"{stamp}-run{run}.rs"
        path.write_text(code, encoding="utf-8")
        print(f"  写出 {path}")

        command = [
            sys.executable,
            str(HERE / "run.py"),
            "--problem",
            args.problem,
            "--candidate",
            str(path),
            "--timeout",
            str(args.timeout),
        ]
        if args.max_n is not None:
            command += ["--max-n", str(args.max_n)]
        result = subprocess.run(command, capture_output=True, text=True)
        output = (result.stdout + result.stderr).strip()
        print(output)
        first = output.splitlines()[0] if output else "NO_OUTPUT"
        verdicts.append(first)

    print("\n汇总：")
    for index, verdict in enumerate(verdicts, 1):
        print(f"  run {index}: {verdict}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
