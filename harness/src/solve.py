"""Prompt-only Rust solver. Official judging is performed separately by evaluate.py."""

import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from hashlib import sha256
from pathlib import Path

if sys.version_info < (3, 10):
    raise SystemExit("Harness requires Python 3.10 or newer.")

try:
    import tomllib
except ModuleNotFoundError:
    tomllib = None

from model import Model, ModelError, metrics, retryable_call
from rustdocs import format_references, lookup
from verification import REPAIRABLE, independent_test_errors, prepare_suite, run_suite


HARNESS = Path(__file__).resolve().parents[1]
ROOT = HARNESS.parent
TASKS = ROOT / "gotcha" / "tasks"
SKILL = (HARNESS / "src" / "rust_skill.txt").read_text(encoding="utf-8")
BASE_SYSTEM = "你是 Rust 程序员，只输出 lib.rs"
FENCE = re.compile(r"^```(?:rust|rs)?[ \t]*\n(.*?)^```[ \t]*$", re.M | re.S | re.I)
TOML_FENCE = re.compile(r"^```toml[ \t]*\n(.*?)^```[ \t]*$", re.M | re.S | re.I)
PIN = re.compile(r"=\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.+-]+)?")
PIN_LINE = re.compile(r"""^([A-Za-z0-9_-]+)\s*=\s*(["'])([^"']+)\2\s*(?:#.*)?$""")
COMPILER_ISSUES = {"CHECK_ERROR", "CHECK_TIMEOUT"}
VARIANTS = ("full", "fast", "verified", "skill")
DEFAULT_VARIANT = "verified"
DEFAULT_ROUNDS = 4
DEFAULT_JOBS = 2


@dataclass
class Attempt:
    status: str
    diagnostic: str
    code: str
    source: str = "model"


def message(role, content):
    return {"role": role, "content": content}


def extract_code(reply):
    reply = reply.strip().replace("\r\n", "\n")
    blocks = FENCE.findall(reply)
    if not blocks and reply.startswith("```"):
        return ""
    code = max(blocks, key=len).strip() if blocks else reply
    return code + "\n" if code else ""


def process_env():
    return {key: value for key, value in os.environ.items()
            if not key.upper().startswith("MIMO_") and key.upper() != "HARNESS_CONFIG"}


def run_tool(args, cwd, timeout, limit=16000, env=None):
    with tempfile.TemporaryFile() as output:
        result = subprocess.run(args, cwd=cwd, env=process_env() if env is None else env, stdin=subprocess.DEVNULL,
                                stdout=output, stderr=subprocess.STDOUT, timeout=timeout)
        length = output.tell()
        output.seek(0)
        data = output.read(limit)
        if length > limit:
            output.seek(-limit // 2, os.SEEK_END)
            data = data[:limit // 2] + b"\n[output truncated]\n" + output.read()
        return result.returncode, data.decode("utf-8", errors="replace")


def dependency_table(prompt):
    """Accept exact, public crates.io dependencies written as TOML in the prompt."""
    dependencies = {}
    for block in TOML_FENCE.findall(prompt.replace("\r\n", "\n")):
        for name, spec in pinned_dependencies(block):
            if not re.fullmatch(r"[A-Za-z0-9_-]+", name):
                raise ValueError("Invalid public dependency name")
            if not isinstance(spec, str) or not PIN.fullmatch(spec):
                raise ValueError("Use exact versions such as crate_name = \"=1.2.3\"")
            if name in dependencies and dependencies[name] != spec:
                raise ValueError(f"Conflicting versions for {name}")
            dependencies[name] = spec
    return dependencies


def pinned_dependencies(block):
    if tomllib is not None:
        return tomllib.loads(block).get("dependencies", {}).items()
    # Python 3.10 supports the documented [dependencies] subset without pip.
    options = []
    in_dependencies = False
    for raw in block.splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("["):
            in_dependencies = line.partition("#")[0].strip() == "[dependencies]"
        elif in_dependencies:
            entry = PIN_LINE.fullmatch(line)
            if not entry:
                raise ValueError('Use exact versions such as crate_name = "=1.2.3"')
            options.append((entry[1], entry[3]))
    return options


def compiler_output(output):
    """Keep rendered diagnostics and whole machine-applicable edit groups."""
    diagnostics = []
    edits = []
    failed = False
    for line in output.splitlines():
        if not line.startswith("{"):
            diagnostics.append(line + "\n")
            continue
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if event.get("reason") != "compiler-message":
            continue
        diagnostic = event["message"]
        diagnostics.append(diagnostic.get("rendered") or diagnostic["message"] + "\n")
        if diagnostic["level"] != "error":
            continue
        failed = True
        for entry in [diagnostic, *diagnostic["children"]]:
            proposed = [span for span in entry["spans"] if span["suggested_replacement"] is not None]
            if proposed and all(span["suggestion_applicability"] == "MachineApplicable"
                                and span["file_name"].replace("\\", "/") == "src/lib.rs"
                                and span["expansion"] is None for span in proposed):
                edits.extend((span["byte_start"], span["byte_end"], span["suggested_replacement"])
                             for span in proposed)
    return "".join(diagnostics), failed, edits


def apply_edits(code, edits):
    original = code.encode("utf-8")
    ordered = sorted(set(edits))
    parts = []
    cursor = 0
    previous_start = -1
    for start, end, text in ordered:
        if start < cursor or start == previous_start or not start <= end <= len(original):
            return code
        parts.extend((original[cursor:start], text.encode("utf-8")))
        cursor = end
        previous_start = start
    parts.append(original[cursor:])
    try:
        return b"".join(parts).decode("utf-8")
    except UnicodeDecodeError:
        return code


def check_code(code, prompt, work, timeout):
    try:
        dependencies = dependency_table(prompt)
        src = work / "src"
        src.mkdir(exist_ok=True)
        (src / "lib.rs").write_bytes(code.encode("utf-8"))
        manifest = '[package]\nname = "task"\nversion = "0.1.0"\nedition = "2021"\n[workspace]\n[dependencies]\n'
        manifest += "".join(f'{name} = "{spec}"\n' for name, spec in sorted(dependencies.items()))
        (work / "Cargo.toml").write_text(manifest, encoding="utf-8")
        status, output = run_tool(
            [os.environ.get("CARGO", "cargo"), "check", "--offline", "--lib", "--message-format=json"],
            work, timeout, limit=2_000_000,
        )
        diagnostic, failed, edits = compiler_output(output)
        if len(diagnostic) > 7000:
            diagnostic = diagnostic[:5000] + "\n[output truncated]\n" + diagnostic[-2000:]
        if status == 0:
            return "CHECK_OK", diagnostic, []
        if failed or "could not compile `task`" in diagnostic:
            return "COMPILE_ERROR", diagnostic, edits
        return "CHECK_ERROR", diagnostic, []
    except subprocess.TimeoutExpired:
        return "CHECK_TIMEOUT", f"Cargo check exceeded {timeout}s", []
    except (OSError, ValueError, AttributeError) as error:
        return "CHECK_ERROR", str(error), []


def ask_candidate(model, messages):
    try:
        code = extract_code(model.ask(messages))
    except ModelError:
        last = model.calls[-1]
        return "", last.status, retryable_call(last)
    return code, None if code else "NO_ANSWER", False


def initial_verification(prompt, model, references, rounds, messages, jobs):
    if jobs == 1 or rounds < 2:
        before = len(model.calls)
        suite = prepare_suite(prompt, model, references, rounds, extract_code)
        return suite, len(model.calls) - before, None
    tester, implementer = model.branch(), model.branch()
    with ThreadPoolExecutor(max_workers=2) as pool:
        suite = pool.submit(prepare_suite, prompt, tester, references, rounds, extract_code)
        draft = pool.submit(ask_candidate, implementer, messages)
        verification, first_draft = suite.result(), draft.result()
    model.calls.extend(tester.calls)
    model.calls.extend(implementer.calls)
    return verification, len(tester.calls), first_draft


def feedback_instruction(status, diagnostic):
    if status in REPAIRABLE:
        guidance = (
            "独立行为测试没有通过。依据原题检查并修复实现，保持公开接口与题面约束。"
            "不要硬编码失败用例，若测试与题面冲突，以题面为准。"
        )
    else:
        guidance = "以下是 cargo check 的诊断。依据原题约束修复，并保留公开接口。"
    return f"{guidance}仅返回完整 lib.rs。\n\n{diagnostic}"


def repair_messages(initial, code, status, diagnostic, failures, repeated=False):
    instruction = feedback_instruction(status, diagnostic)
    if repeated:
        instruction = "这份候选与此前失败的版本完全相同，本轮复用已有诊断。\n" + instruction
    previous = []
    for candidate, (outcome, detail) in list(failures.items())[-3:]:
        if candidate == code:
            continue
        signals = ("error:", "error[", "FAILED", "assertion", "left:", "right:")
        lines = [line.strip() for line in detail.splitlines() if any(item in line for item in signals)]
        previous.append(f"{outcome}: " + "\n".join(lines[:5])[:550])
    if previous:
        instruction += "\n\n此前失败的诊断摘要（请避免重复）：\n" + "\n".join(previous[-2:])
    return initial + [message("assistant", code), message("user", instruction)]


def solve(prompt, model, variant, rounds, check_timeout, *, use_rustdoc=True, verify_timeout=30, jobs=1):
    if jobs not in (1, 2):
        raise ValueError("jobs must be 1 or 2")
    started = time.monotonic()
    status_docs, rustc, references = ("DISABLED", None, [])
    if use_rustdoc and variant != "skill":
        status_docs, rustc, references = lookup(prompt)
    reference_text = format_references(rustc, references) if references else ""
    test_references = "\n".join(f"{ref.api}: {ref.signature}" for ref in references)
    system = f"{BASE_SYSTEM}\n\n{SKILL}"
    if reference_text:
        system += "\n\n" + reference_text
    initial = [message("system", system), message("user", prompt)]
    messages = initial
    first_call = len(model.calls)
    max_rounds = 1 if variant == "skill" else rounds

    def budget_left():
        return max_rounds - (len(model.calls) - first_call)

    verification, test_calls, first_draft = None, 0, None
    test_retry = candidate_retry = False
    suite_repaired = False
    initial_timeout = False
    if variant == "verified":
        verification, test_calls, first_draft = initial_verification(
            prompt, model, test_references, rounds, initial, jobs)
        initial_timeout = any(call.status == "TIMEOUT" for call in model.calls[first_call:])
        needed = 1 if first_draft and first_draft[0] else 2
        if not initial_timeout and verification.get("retryable") and budget_left() >= needed:
            test_retry = True
            verification = prepare_suite(prompt, model, test_references, rounds, extract_code, retry=True)
    attempts = []
    last_code = None
    last_compiling = None
    reviewed = False
    status = "NO_ANSWER"
    allow_candidates = not initial_timeout and (verification is None or verification["status"] == "READY")
    if initial_timeout:
        status = "TIMEOUT"
    elif not allow_candidates:
        status = verification["status"]
    verified_code = None
    failures = {}
    pending = first_draft
    with tempfile.TemporaryDirectory(prefix="rust-harness-", ignore_cleanup_errors=verification is not None) as temp:
        while allow_candidates and (pending is not None or budget_left() > 0):
            code, error, transient = pending if pending is not None else ask_candidate(model, messages)
            pending = None
            if error:
                status = error
                if variant == "verified" and transient and not candidate_retry and budget_left() > 0:
                    candidate_retry = True
                    brief = messages[0]["content"] + "\n提交最小且完整的实现，避免长示例和长注释。"
                    messages = [message("system", brief), *messages[1:]]
                    continue
                break
            last_code = code
            if variant == "skill":
                attempts.append(Attempt("UNCHECKED", "", code))
                status = "OUTPUT"
                break
            if code in failures:
                status, diagnostic = failures[code]
                attempts.append(Attempt("REPEATED_CANDIDATE", diagnostic, code, "memory"))
                messages = repair_messages(initial, code, status, diagnostic, failures, repeated=True)
                continue
            check, diagnostic, edits = check_code(code, prompt, Path(temp), check_timeout)
            attempts.append(Attempt(check, diagnostic, code))
            if check == "COMPILE_ERROR" and edits:
                patched = apply_edits(code, edits)
                if patched != code:
                    patched_check, patched_diagnostic, _ = check_code(patched, prompt, Path(temp), check_timeout)
                    attempts.append(Attempt(patched_check, patched_diagnostic, patched, "rustc"))
                    if patched_check == "CHECK_OK":
                        code, check, diagnostic = patched, patched_check, patched_diagnostic
            status = check
            if check in COMPILER_ISSUES:
                break
            if check == "CHECK_OK" and verification is not None:
                status, log, counts = run_suite(Path(temp), verification["suite"], verify_timeout,
                                                run_tool, compiler_output)
                verification.update(status=status, counts=counts)
                attempts.append(Attempt(status, log, code, "verification"))
                if status == "VERIFY_TEST_COMPILE_ERROR" and verification["source"] == "model":
                    test_error = independent_test_errors(prompt, Path(temp), verification["suite"], log,
                                                         verify_timeout, run_tool, compiler_output)
                    if test_error and budget_left() > 0 and not suite_repaired:
                        suite_repaired = True
                        fixed_suite = prepare_suite(prompt, model, test_references, rounds, extract_code,
                                                    correction=(verification["generated_source"], test_error))
                        if fixed_suite["status"] == "READY":
                            verification = fixed_suite
                            failures.clear()
                            pending = (code, None, False)
                            continue
                    if test_error:
                        status = verification["status"] = "VERIFY_TEST_INVALID"
                        break
                if status == "BEHAVIOR_TESTS_PASS":
                    verified_code = code
                    verification["code_sha256"] = sha256(code.encode("utf-8")).hexdigest()
                    break
                if status not in REPAIRABLE:
                    break
                diagnostic = log
            elif check == "CHECK_OK":
                last_compiling = code
                if reviewed or variant == "fast":
                    break
                reviewed = True
                instruction = (
                    "本地 cargo check 已通过。对照题面逐条审查行为、边界、失败路径、"
                    "资源和并发语义。仅返回审查后的完整 lib.rs，若无需调整则原样返回。"
                )
                if budget_left() > 0:
                    messages = initial + [message("assistant", code), message("user", instruction)]
                continue
            failures[code] = status, diagnostic
            if budget_left() > 0:
                messages = repair_messages(initial, code, status, diagnostic, failures)
    chosen = verified_code if verification is not None else last_compiling or last_code
    if verification is not None and verification["status"] == "READY":
        verification["status"] = "VERIFY_NOT_RUN"
    if verification is not None:
        verification.pop("generated_source", None)
    return chosen, {"variant": variant, "round_limit": max_rounds, "status": status,
                    "output_check": "BEHAVIOR_TESTS_PASS" if verified_code else "CHECK_OK" if last_compiling else next(
                        (attempt.status for attempt in reversed(attempts) if attempt.source == "model"), None),
                    "local_repairs": sum(attempt.source == "rustc" and attempt.status == "CHECK_OK"
                                         for attempt in attempts),
                    "solve_seconds": round(time.monotonic() - started, 3),
                    "jobs": jobs,
                    "initial_parallel": first_draft is not None and test_calls > 0,
                    "transport_retries": {"verification": int(test_retry), "candidate": int(candidate_retry)},
                    "suite_repaired": suite_repaired,
                    "reused_failures": sum(attempt.source == "memory" for attempt in attempts),
                    "rustdoc": {"status": status_docs, "rustc": rustc,
                                "apis": [{"name": ref.api, "stable_since": ref.stable_since} for ref in references]},
                    **({"verification": verification} if verification is not None else {}),
                    **metrics(model.calls[first_call:])}, attempts


def save_solution(output, code, report, attempts):
    output.mkdir(parents=True, exist_ok=True)
    if any(output.iterdir()):
        raise ValueError("Output directory must be empty")
    if code is not None:
        (output / "src").mkdir()
        (output / "src" / "lib.rs").write_bytes(code.encode("utf-8"))
    verification = report.get("verification")
    if verification and (suite := verification.pop("suite", None)):
        (output / "verification.rs").write_bytes(suite.encode("utf-8"))
        verification["suite_file"] = "verification.rs"
    rounds = []
    for number, attempt in enumerate(attempts, 1):
        diagnostic_path = f"check-{number}.txt"
        attempt_path = f"attempt-{number}.rs"
        (output / diagnostic_path).write_text(attempt.diagnostic, encoding="utf-8")
        (output / attempt_path).write_text(attempt.code, encoding="utf-8")
        rounds.append({"round": number, "check": attempt.status, "source": attempt.source,
                       "diagnostic": diagnostic_path, "attempt": attempt_path})
    report["rounds"] = rounds
    (output / "run.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def positive(value):
    number = int(value)
    if number < 1:
        raise argparse.ArgumentTypeError("must be positive")
    return number


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("prompt", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--variant", choices=VARIANTS, default=DEFAULT_VARIANT)
    parser.add_argument("--rounds", type=positive, default=DEFAULT_ROUNDS)
    parser.add_argument("--check-timeout", type=positive, default=45)
    parser.add_argument("--verify-timeout", type=positive, default=30, help="timeout for each behavior test build or run")
    parser.add_argument("--jobs", type=int, choices=(1, 2), default=DEFAULT_JOBS,
                        help="overlap independent test creation and drafting in verified mode")
    parser.add_argument("--no-rustdoc", action="store_true", help="skip local standard library documentation")
    args = parser.parse_args()
    try:
        prompt_path = args.prompt if args.prompt.is_file() else ROOT / args.prompt
        output = args.output.resolve()
        if output.is_relative_to(TASKS.resolve()):
            raise ValueError("Output directory must be outside the task directory")
        if output.exists() and (not output.is_dir() or any(output.iterdir())):
            raise ValueError("Output directory must be empty")
        prompt = prompt_path.read_bytes().decode("utf-8")
        model = Model()
        code, report, attempts = solve(prompt, model, args.variant, args.rounds, args.check_timeout,
                                       use_rustdoc=not args.no_rustdoc, verify_timeout=args.verify_timeout,
                                       jobs=args.jobs)
        report["config"] = model.config()
        save_solution(output, code, report, attempts)
        status = report["output_check"] if code is not None else report["status"]
        print(f"{status} | requests={report['requests']} | {output}")
        return 0 if code is not None else 1
    except (OSError, ValueError) as error:
        print(error, file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
