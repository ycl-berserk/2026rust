"""Serial development-set evaluation using the unchanged course baseline and judge."""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from threading import Thread

from model import Model, ModelError, metrics
from solve import (BASE_SYSTEM, DEFAULT_JOBS, DEFAULT_ROUNDS, DEFAULT_VARIANT, HARNESS, ROOT, TASKS,
                   VARIANTS, compiler_output, positive, process_env, run_tool, save_solution, solve)


RBENCH = ROOT / "final" / "rbench"
CONCEPTS = {
    "03-008": "自定义运算符和返回类型",
    "03-154": "文件时间戳", "03-170": "文件锁错误类型", "03-176": "文件锁错误类型",
    "03-177": "文件锁错误类型", "03-204": "文件锁错误类型", "03-210": "文件锁错误类型",
    "03-212": "文件锁错误类型", "03-290": "写锁原子降级",
    "03-292": "单次零初始化分配", "03-294": "零分配格式化",
    "03-268": "文件锁错误类型", "03-269": "文件锁错误类型", "03-275": "文件锁错误类型",
    "03-301": "文件锁错误类型", "03-302": "文件锁错误类型",
    "03-305": "文件锁错误类型", "03-306": "文件锁错误类型",
    "03-279": "中毒恢复与写锁降级", "03-304": "中毒恢复与写锁降级",
    "03-254": "Box 内容移动", "03-255": "条件窥视与消费", "03-283": "零分配格式化",
}
JUDGED = {"PASS", "COMPILE_ERROR", "TEST_FAIL", "TIMEOUT"}


def course_binaries(cargo, target):
    build = [cargo, "build", "--locked", "--release", "--target-dir", str(target),
             "--message-format=json", "--bin", "judge", "--bin", "baseline"]
    status, log = run_tool(build, RBENCH, 600, limit=2_000_000)
    if status != 0:
        diagnostic, _, _ = compiler_output(log)
        raise ValueError(diagnostic or "Could not build the course tools")
    binaries = {}
    for line in log.splitlines():
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if event.get("reason") == "compiler-artifact" and event.get("executable"):
            name = event.get("target", {}).get("name")
            if name in {"baseline", "judge"}:
                executable = Path(event["executable"]).resolve()
                if executable.is_file() and executable.is_relative_to(target.resolve()):
                    binaries[name] = str(executable)
    if len(binaries) != 2:
        raise ValueError("Cargo did not report both native course tool executables")
    return binaries


@contextmanager
def baseline_gateway(model, prompt):
    """Meter exactly one upstream request made by the official baseline binary."""
    responses = []

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass

        def do_POST(self):
            try:
                if responses or self.path != "/v1/chat/completions":
                    raise ValueError("unexpected request or repeated baseline call")
                size = int(self.headers["Content-Length"])
                if not 0 < size <= 2_000_000:
                    raise ValueError("invalid message length")
                request = json.loads(self.rfile.read(size))
                expected = [{"role": "system", "content": BASE_SYSTEM}, {"role": "user", "content": prompt}]
                if (request["messages"] != expected or request["model"] != model.config()["model"]
                        or request["temperature"] != 1 or request["thinking"] != {"type": "enabled"}
                        or request.get("max_tokens") != model.max_tokens
                        or ("max_tokens" in request) != (model.max_tokens is not None)):
                    raise ValueError("course baseline configuration differs")
                responses.append(True)
                reply = model.ask(request["messages"])
                status, result = 200, {"choices": [{"message": {"content": reply}}]}
            except ModelError:
                # The class baseline is one attempt. Stop the binary's HTTP retry loop.
                status, result = 400, {"error": "upstream request failed"}
            except (ValueError, KeyError, TypeError):
                status, result = 400, {"error": "invalid course baseline request"}
            encoded = json.dumps(result).encode()
            self.send_response(status)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(encoded)))
            self.end_headers()
            try:
                self.wfile.write(encoded)
            except (ConnectionError, OSError):
                pass

    with HTTPServer(("127.0.0.1", 0), Handler) as server:
        thread = Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            yield f"http://127.0.0.1:{server.server_port}/v1"
        finally:
            server.shutdown()
            thread.join()


def run_baseline(model, task, output, binary, judge_timeout):
    start = len(model.calls)
    output.mkdir()
    with tempfile.TemporaryDirectory(prefix="harness-v0-") as temp:
        copy = Path(temp) / task.name

        def ignore(directory, names):
            skipped = {"ai", "target", ".git"}
            if Path(directory) == task / "src":
                skipped.add("lib.rs")
            return skipped.intersection(names)

        shutil.copytree(task, copy, ignore=ignore)
        (copy / "src" / "lib.rs").write_text("", encoding="utf-8")
        # Rust's read_to_string preserves newlines and the BOM.
        prompt = (copy / "prompt.md").read_bytes().decode("utf-8")
        with baseline_gateway(model, prompt) as gateway:
            env = process_env()
            env.update(MIMO_BASE_URL=gateway, MIMO_API_KEY="local-meter",
                       MIMO_MODEL=model.config()["model"],
                       MIMO_HTTP_TIMEOUT_SECS=str(model.timeout + 5),
                       RBENCH_TEST_TIMEOUT_SECS=str(judge_timeout))
            if model.max_tokens is not None:
                env["MIMO_MAX_TOKENS"] = str(model.max_tokens)
            _, log = run_tool([binary, str(copy), "--runs", "1"], copy,
                              model.timeout + judge_timeout + 20, env=env)
        (output / "baseline.log").write_text(log, encoding="utf-8")
        result = copy / "ai" / "result.txt"
        if result.is_file():
            shutil.copyfile(result, output / "baseline-result.txt")
            match = re.search(r"^run 1: ([A-Z_]+)$", result.read_text(encoding="utf-8"), re.M)
        else:
            match = None
        attempt = copy / "ai" / "attempt.rs"
        if attempt.is_file():
            (output / "src").mkdir()
            shutil.copyfile(attempt, output / "src" / "lib.rs")
    calls = model.calls[start:]
    baseline_verdict = match[1] if match else "JUDGE_ERROR"
    verdict = calls[-1].status if calls and calls[-1].status != "OK" else baseline_verdict
    timeout_stage = "request" if verdict == "TIMEOUT" and any(call.status == "TIMEOUT" for call in calls) else None
    if verdict == "TIMEOUT" and timeout_stage is None:
        timeout_stage = "judge"
    return {"verdict": verdict, "baseline_verdict": baseline_verdict,
            "timeout_stage": timeout_stage, **metrics(calls)}


def run_harness(model, task, output, variant, rounds, check_timeout, judge, judge_timeout, *,
                use_rustdoc=True, verify_timeout=30, jobs=1):
    prompt = (task / "prompt.md").read_bytes().decode("utf-8")
    code, report, attempts = solve(prompt, model, variant, rounds, check_timeout,
                                  use_rustdoc=use_rustdoc, verify_timeout=verify_timeout, jobs=jobs)
    save_solution(output, code, report, attempts)
    if code is None:
        status = report["status"]
        if variant == "verified" and status not in {"CLIENT_TIMEOUT", "TOKEN_TRUNCATED"}:
            status = "UNVERIFIED"
        return scored_result(report, status)
    env = process_env()
    env["RBENCH_TEST_TIMEOUT_SECS"] = str(judge_timeout)
    _, log = run_tool([judge, str(task), str(output / "src" / "lib.rs")], output,
                      judge_timeout + 15, env=env)
    (output / "judge.log").write_text(log, encoding="utf-8")
    match = re.search(r"^VERDICT: ([A-Z_]+)\r?$", log, re.M)
    judge_verdict = match[1] if match else "JUDGE_ERROR"
    return scored_result(report, judge_verdict, judge_verdict=judge_verdict)


def scored_result(report, verdict, *, judge_verdict=None):
    if report["request_timeouts"]:
        verdict, timeout_stage = "TIMEOUT", "request"
    else:
        timeout_stage = "judge" if judge_verdict == "TIMEOUT" else None
    return {"verdict": verdict, "judge_verdict": judge_verdict, "timeout_stage": timeout_stage, **report}


def summary(rows):
    groups = {}
    for row in rows:
        for group in (row["variant"], f"{row['variant']} / {row['concept']}"):
            stats = groups.setdefault(group, {"runs": 0, "judged": 0, "passed": 0,
                                              "requests": 0, "reported_tokens": 0, "token_coverage": 0,
                                              "timeouts": 0, "request_timeouts": 0})
            stats["runs"] += 1
            stats["judged"] += row["verdict"] in JUDGED
            stats["passed"] += row["verdict"] == "PASS"
            stats["timeouts"] += row["verdict"] == "TIMEOUT"
            stats["request_timeouts"] += row.get("request_timeouts", 0)
            stats["requests"] += row["requests"]
            stats["reported_tokens"] += row["total_tokens"] or 0
            stats["token_coverage"] += row["total_tokens_reported_calls"]
    for stats in groups.values():
        stats["pass_rate"] = stats["passed"] / stats["judged"] if stats["judged"] else None
        stats["pass_rate_per_run"] = stats["passed"] / stats["runs"]
        stats["requests_per_run"] = stats["requests"] / stats["runs"]
        if not stats["token_coverage"]:
            stats["reported_tokens"] = None
    return groups


def save_report(output, config, rows):
    temp = output / "summary.tmp"
    temp.write_text(json.dumps({"config": config, "rows": rows, "summary": summary(rows)},
                               ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    temp.replace(output / "summary.json")


def select_tasks(filters):
    available = sorted(path for path in TASKS.iterdir() if (path / "prompt.md").is_file())
    if not filters:
        return available
    selected = [path for path in available if path.name in filters or path.name[:6] in filters]
    if len(selected) != len(set(filters)):
        raise ValueError("--task must name an official task once, by full name or six-character ID")
    return selected


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--task", action="append", default=[])
    parser.add_argument("--variants", nargs="+", choices=("v0", *VARIANTS), default=("v0", DEFAULT_VARIANT))
    parser.add_argument("--runs", type=positive, default=1)
    parser.add_argument("--rounds", type=positive, default=DEFAULT_ROUNDS)
    parser.add_argument("--check-timeout", type=positive, default=45)
    parser.add_argument("--judge-timeout", type=positive, default=180)
    parser.add_argument("--verify-timeout", type=positive, default=30)
    parser.add_argument("--jobs", type=int, choices=(1, 2), default=DEFAULT_JOBS)
    parser.add_argument("--no-rustdoc", action="store_true", help="skip local Rust standard library documentation")
    args = parser.parse_args()
    output = args.output.resolve()
    if output.is_relative_to(TASKS.resolve()) or len(args.variants) != len(set(args.variants)):
        parser.error("Choose a fresh output outside official tasks and distinct variants")
    tasks = select_tasks(args.task)
    model = Model()
    output.mkdir(parents=True, exist_ok=False)
    cargo = os.environ.get("CARGO", "cargo")
    rustc = os.environ.get("RUSTC", "rustc")
    status, version = run_tool([rustc, "--version"], ROOT, 20)
    if status != 0:
        raise SystemExit(version)
    config = model.config() | {"rustc": version.strip(), "variants": list(args.variants),
                               "tasks": [task.name for task in tasks], "runs": args.runs,
                               "rounds": args.rounds, "check_timeout": args.check_timeout,
                               "judge_timeout": args.judge_timeout}
    config["rustdoc_enabled"] = not args.no_rustdoc
    config["verify_timeout"] = args.verify_timeout
    config["jobs"] = args.jobs
    rows = []
    save_report(output, config, rows)
    binaries = course_binaries(cargo, HARNESS / "target" / "rbench")
    judge, baseline = binaries["judge"], binaries["baseline"]
    for task in tasks:
        for trial in range(1, args.runs + 1):
            for variant in args.variants:
                run_dir = output / task.name / f"run-{trial}" / variant
                run_dir.parent.mkdir(parents=True, exist_ok=True)
                start = len(model.calls)
                try:
                    if variant == "v0":
                        result = run_baseline(model, task, run_dir, baseline, args.judge_timeout)
                    else:
                        result = run_harness(model, task, run_dir, variant, args.rounds,
                                             args.check_timeout, judge, args.judge_timeout,
                                             use_rustdoc=not args.no_rustdoc, verify_timeout=args.verify_timeout,
                                             jobs=args.jobs)
                except (OSError, subprocess.TimeoutExpired) as error:
                    result = {"verdict": "JUDGE_ERROR", "detail": type(error).__name__, **metrics(model.calls[start:])}
                rows.append(result | {"task": task.name, "concept": CONCEPTS.get(task.name[:6], "未分类"),
                                      "variant": variant, "trial": trial})
                save_report(output, config, rows)
                print(f"{task.name} {trial} {variant} {result['verdict']} requests={result['requests']}", flush=True)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.TimeoutExpired) as error:
        print(f"Evaluation could not continue: {error}", file=sys.stderr)
        raise SystemExit(2)
