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

from model import Model, ModelError, SolveTimeout, metrics, retryable_call
from rustdocs import format_references, lookup
from verification import (
    REPAIRABLE, apply_expectation_edits, correct_failed_expectations, independent_test_errors, prepare_suite, run_suite,
)


HARNESS = Path(__file__).resolve().parents[1]
ROOT = HARNESS.parent
TASKS = ROOT / "gotcha" / "tasks"
SKILL = (HARNESS / "src" / "rust_skill.txt").read_text(encoding="utf-8")
BASE_SYSTEM = "你是 Rust 程序员，只输出 lib.rs"
SOLVER_SYSTEM = "你是 Rust 程序员，默认只输出 lib.rs。收到修复请求时按要求的格式返回修改。"
FENCE = re.compile(r"^```(?:rust|rs)?[ \t]*\n(.*?)^```[ \t]*$", re.M | re.S | re.I)
SUITE_REPAIR = re.compile(r"```rust-test[ \t]*\n(.*?)\n```", re.S)
EXPECTATION_EDIT = re.compile(r"```rust-test-edit[ \t]*\n(.*?)\n```", re.S)
SOURCE_EDIT = re.compile(r"```rust-edit[ \t]*\n(.*?)\n```", re.S)
EDIT_INSTRUCTION = (
    '如果只需局部修改，可返回一个 rust-edit 代码块，内容是 JSON 数组，'
    '每项包含 old 和 new 字符串。old 必须逐字匹配原候选中唯一一段源码，'
    '各项互不重叠。需要较大改动时直接返回完整 lib.rs。'
)
TOML_FENCE = re.compile(r"^```toml[ \t]*\n(.*?)^```[ \t]*$", re.M | re.S | re.I)
PIN = re.compile(r"=\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.+-]+)?")
PIN_LINE = re.compile(r"""^([A-Za-z0-9_-]+)\s*=\s*(["'])([^"']+)\2\s*(?:#.*)?$""")
COMPILER_ISSUES = {"CHECK_ERROR", "CHECK_TIMEOUT"}
VARIANTS = ("full", "fast", "verified", "skill")
DEFAULT_VARIANT = "verified"
DEFAULT_ROUNDS = 4
DEFAULT_JOBS = 2
TEST_ATTEMPT_SECONDS = 95
TEST_RETRY_SECONDS = 75
CANDIDATE_ATTEMPT_SECONDS = 115
REVIEW_ATTEMPT_SECONDS = 65


@dataclass
class Attempt:
    status: str
    diagnostic: str
    code: str
    source: str = "model"


@dataclass
class CheckedDraft:
    code: str
    status: str
    diagnostic: str
    attempts: list[Attempt]


@dataclass
class InitialVerification:
    suite: dict
    test_calls: int
    draft: tuple | None = None
    checked: CheckedDraft | None = None
    repair_feedback: list | None = None
    test_restart: str | None = None
    candidate_restart: bool = False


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


def apply_model_edits(source, payload):
    try:
        edits = json.loads(payload)
    except json.JSONDecodeError:
        return ""
    if not isinstance(edits, list) or not edits:
        return ""
    replacements = []
    for edit in edits:
        if (not isinstance(edit, dict) or set(edit) != {"old", "new"}
                or not isinstance(edit["old"], str) or not isinstance(edit["new"], str)):
            return ""
        old, new = edit["old"], edit["new"]
        start = source.find(old)
        if not old or start == -1 or source.find(old, start + 1) != -1:
            return ""
        replacements.append((start, start + len(old), new))
    cursor = 0
    parts = []
    for start, end, new in sorted(replacements):
        if start < cursor:
            return ""
        parts.extend((source[cursor:start], new))
        cursor = end
    parts.append(source[cursor:])
    return "".join(parts).rstrip() + "\n"


def check_code(code, prompt, work, timeout, run=run_tool):
    try:
        dependencies = dependency_table(prompt)
        src = work / "src"
        src.mkdir(exist_ok=True)
        (src / "lib.rs").write_bytes(code.encode("utf-8"))
        manifest = '[package]\nname = "task"\nversion = "0.1.0"\nedition = "2021"\n[workspace]\n[dependencies]\n'
        manifest += "".join(f'{name} = "{spec}"\n' for name, spec in sorted(dependencies.items()))
        (work / "Cargo.toml").write_text(manifest, encoding="utf-8")
        status, output = run(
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


def check_draft(code, prompt, work, timeout, run):
    status, diagnostic, edits = check_code(code, prompt, work, timeout, run)
    attempts = [Attempt(status, diagnostic, code)]
    if status == "COMPILE_ERROR" and edits:
        patched = apply_edits(code, edits)
        if patched != code:
            patched_status, patched_diagnostic, _ = check_code(patched, prompt, work, timeout, run)
            attempts.append(Attempt(patched_status, patched_diagnostic, patched, "rustc"))
            if patched_status == "CHECK_OK":
                return CheckedDraft(patched, patched_status, patched_diagnostic, attempts)
    return CheckedDraft(code, status, diagnostic, attempts)


def ask_model(model, messages, attempt_timeout=None):
    try:
        return model.ask(messages, attempt_timeout=attempt_timeout), None, False
    except SolveTimeout:
        return "", "SOLVE_TIMEOUT", False
    except ModelError:
        last = model.calls[-1]
        return "", last.status, retryable_call(last)


def ask_candidate(model, messages, attempt_timeout=None):
    reply, error, transient = ask_model(model, messages, attempt_timeout)
    code, invalid_edit = extract_candidate(reply, messages)
    if invalid_edit:
        return "", "INVALID_EDIT", False
    return code, error or (None if code else "NO_ANSWER"), transient


def extract_candidate(reply, messages):
    edit = SOURCE_EDIT.fullmatch(reply.strip().replace("\r\n", "\n"))
    if edit and messages[-2]["role"] == "assistant":
        code = apply_model_edits(messages[-2]["content"], edit[1])
        return code, not code
    return extract_code(reply), bool(edit)


def review_behavior(model, messages, suite, diagnostic, attempt_timeout=None):
    instruction = (
        "先对照题面手算失败输入的预期结果，再决定错误来自实现还是生成测试。"
        "若测试输入未触发它声称覆盖的分支，或者错误来自测试的准备代码，只返回 REGENERATE_SUITE。"
        "若单行 assert_eq! 的期望值与题面冲突，只返回 rust-test-edit 代码块。"
        '块内是 JSON 对象，键是失败日志中的行号，值是该行的新 Rust 期望表达式，例如 {"12":"Some(&42)"}。'
        "只列出日志已定位的失败断言。"
        f"若实现有误，{EDIT_INSTRUCTION}不要附带解释。"
        "\n\n当前生成测试（第 1 行的安全属性及文件末尾的 harness_fixture 由工具添加）：\n"
        + "\n".join(f"{number}: {line}" for number, line in enumerate(suite.splitlines(), 2))
    )
    last = messages[-1]["content"]
    feedback = messages[:-1] + [message("user", last + "\n\n" + instruction)]
    reply, error, transient = ask_model(model, feedback, attempt_timeout)
    normalized = reply.strip().replace("\r\n", "\n")
    if normalized == "REGENERATE_SUITE":
        return None, ("", "REGENERATE_SUITE", False)
    edit = EXPECTATION_EDIT.fullmatch(normalized)
    replacement = SUITE_REPAIR.fullmatch(normalized)
    if edit or replacement:
        fixed = (apply_expectation_edits(suite, edit[1], diagnostic) if edit
                 else correct_failed_expectations(suite, replacement[1].strip("\n") + "\n", diagnostic))
        if fixed is not None:
            return fixed, None
        return None, ("", "VERIFY_DISAGREEMENT", False)
    code, invalid_edit = extract_candidate(reply, feedback)
    if invalid_edit:
        return None, ("", "INVALID_EDIT", False)
    return None, (code, error or (None if code else "NO_ANSWER"), transient)


def concise_candidate(messages):
    brief = messages[0]["content"] + "\n使用题面和给定 API 签名，提交最小且完整的实现。"
    return [message("system", brief), *messages[1:]]


def initial_verification(prompt, model, references, rounds, messages, jobs, check_first, bounded=False):
    test_limit = TEST_ATTEMPT_SECONDS if bounded else None
    code_limit = CANDIDATE_ATTEMPT_SECONDS if bounded else None
    if jobs == 1 or rounds < 2:
        before = len(model.calls)
        suite = prepare_suite(prompt, model, references, rounds, extract_code, attempt_timeout=test_limit)
        return InitialVerification(suite, len(model.calls) - before)
    tester, implementer = model.branch(), model.branch()
    checked, feedback = None, None
    restarted_candidate = False

    def generate_suite():
        result = prepare_suite(prompt, tester, references, rounds, extract_code, attempt_timeout=test_limit)
        reason = result["status"]
        if bounded and rounds >= 4 and reason in {"ATTEMPT_TIMEOUT", "VERIFY_NO_SUITE"} and not result.get("retryable"):
            return prepare_suite(prompt, tester, references, rounds, extract_code, retry=True,
                                 attempt_timeout=TEST_RETRY_SECONDS), reason
        return result, None

    with ThreadPoolExecutor(max_workers=2) as pool:
        suite = pool.submit(generate_suite)
        first_draft = pool.submit(ask_candidate, implementer, messages, code_limit).result()
        if bounded and rounds >= 4 and first_draft[1] == "ATTEMPT_TIMEOUT":
            restarted_candidate = True
            first_draft = pool.submit(ask_candidate, implementer, concise_candidate(messages), code_limit).result()
        if first_draft[0] and not suite.done():
            checked = check_first(first_draft[0])
            if checked.status == "COMPILE_ERROR" and rounds > 2 and not restarted_candidate and not suite.done():
                feedback = repair_messages(messages, checked.code, checked.status, checked.diagnostic, {})
                first_draft = pool.submit(ask_candidate, implementer, feedback, code_limit).result()
        verification, test_restart = suite.result()
    model.calls.extend(tester.calls)
    model.calls.extend(implementer.calls)
    return InitialVerification(verification, len(tester.calls), first_draft, checked, feedback,
                               test_restart, restarted_candidate)


def feedback_instruction(status, diagnostic, *, behavior_review=False):
    if status in REPAIRABLE:
        guidance = (
            "独立行为测试没有通过。依据原题检查并修复实现，保持公开接口与题面约束。"
            "不要硬编码失败用例，若测试与题面冲突，以题面为准。"
        )
    else:
        guidance = "以下是 cargo check 的诊断。依据原题约束修复，并保留公开接口。"
    output = "" if behavior_review else EDIT_INSTRUCTION
    return f"{guidance}{output}\n\n{diagnostic}"


def repair_messages(initial, code, status, diagnostic, failures, repeated=False, *, behavior_review=False):
    instruction = feedback_instruction(status, diagnostic, behavior_review=behavior_review)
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


def solve(prompt, model, variant, rounds, check_timeout, *, use_rustdoc=True, verify_timeout=30,
          jobs=1, solve_timeout=None, runtime_rustdoc=False):
    if jobs not in (1, 2):
        raise ValueError("jobs must be 1 or 2")
    started = time.monotonic()
    deadline = started + solve_timeout if solve_timeout is not None else None
    if deadline is not None:
        model = model.with_deadline(deadline)

    def run_with_budget(args, cwd, timeout, **kwargs):
        if deadline is not None:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                raise subprocess.TimeoutExpired(args, timeout)
            timeout = min(timeout, remaining)
        return run_tool(args, cwd, timeout, **kwargs)

    status_docs, rustc, references = ("DISABLED", None, [])
    if use_rustdoc and variant != "skill":
        status_docs, rustc, references = lookup(prompt, runtime_version=runtime_rustdoc)
    reference_text = format_references(rustc, references, runtime_version=runtime_rustdoc) if references else ""
    prompt_words = set(re.findall(r"[A-Za-z_]\w*", prompt))
    test_reference_lines = []
    for ref in references:
        description = ""
        if ref.api.count("::") > 2 and ref.api.rsplit("::", 1)[-1] in prompt_words and ref.description:
            description = " " + ref.description[:240]
        test_reference_lines.append(f"{ref.api}: {ref.signature}{description}")
    test_references = "\n".join(test_reference_lines)
    if runtime_rustdoc and references:
        test_references = f"本次评测 API 以本机工具链 {rustc} 为准。\n" + test_references
    system = f"{SOLVER_SYSTEM}\n\n{SKILL}"
    if reference_text:
        system += "\n\n" + reference_text
    initial = [message("system", system), message("user", prompt)]
    messages = initial
    first_call = len(model.calls)
    max_rounds = 1 if variant == "skill" else rounds

    def budget_left():
        return max_rounds - (len(model.calls) - first_call)

    verification, initial_run = None, None
    test_retry = candidate_retry = False
    test_restart = None
    candidate_restart = False
    suite_repaired = False
    suite_regenerated = False
    behavior_reviews = expectation_repairs = 0
    bounded = variant == "verified" and solve_timeout is not None
    code_limit = CANDIDATE_ATTEMPT_SECONDS if bounded else None
    attempts = []
    last_code = None
    last_compiling = None
    checked_code = None
    reviewed = False
    status = "NO_ANSWER"
    verified_code = None
    failures = {}
    pending, prechecked = None, None
    with tempfile.TemporaryDirectory(prefix="rust-harness-", ignore_cleanup_errors=variant == "verified") as temp:
        work = Path(temp)
        allow_candidates = True
        if variant == "verified":
            def check_first(code):
                return check_draft(code, prompt, work, check_timeout, run_with_budget)

            initial_run = initial_verification(prompt, model, test_references, rounds, initial, jobs, check_first,
                                               bounded=bounded)
            verification, pending = initial_run.suite, initial_run.draft
            test_restart, candidate_restart = initial_run.test_restart, initial_run.candidate_restart
            initial_timeout = any(call.status == "TIMEOUT" for call in model.calls[first_call:])
            needed = 1 if pending and pending[0] else 2
            if not initial_timeout and test_restart is None and budget_left() >= needed:
                test_retry = bool(verification.get("retryable"))
                if bounded and not test_retry and verification["status"] in {"ATTEMPT_TIMEOUT", "VERIFY_NO_SUITE"}:
                    test_restart = verification["status"]
                if test_retry or test_restart:
                    verification = prepare_suite(prompt, model, test_references, rounds, extract_code, retry=True,
                                                 attempt_timeout=TEST_RETRY_SECONDS if bounded else None)
            if (bounded and test_retry and verification["status"] == "ATTEMPT_TIMEOUT"
                    and pending and pending[0] and initial_run.repair_feedback is None and budget_left() > 0):
                initial_run.checked = initial_run.checked or check_first(pending[0])
                if initial_run.checked.status == "CHECK_OK":
                    test_restart = "TRANSPORT_THEN_ATTEMPT_TIMEOUT"
                    verification = prepare_suite(prompt, model, test_references, rounds, extract_code, retry=True,
                                                 attempt_timeout=TEST_RETRY_SECONDS)
            allow_candidates = not initial_timeout and verification["status"] == "READY"
            if not allow_candidates:
                status = "TIMEOUT" if initial_timeout else verification["status"]
            elif initial_run.repair_feedback is not None:
                checked = initial_run.checked
                attempts.extend(checked.attempts)
                failures[checked.code] = (checked.status, checked.diagnostic)
                messages = initial_run.repair_feedback
            else:
                prechecked = initial_run.checked

        while allow_candidates and (pending is not None or budget_left() > 0):
            code, error, transient = pending if pending is not None else ask_candidate(model, messages, code_limit)
            pending = None
            if error:
                status = error
                if error == "INVALID_EDIT" and budget_left() > 0:
                    messages = messages[:-1] + [message(
                        "user", messages[-1]["content"] + "\n上次局部修改无法应用。请返回完整 lib.rs。")]
                    continue
                if bounded and error == "ATTEMPT_TIMEOUT" and not candidate_restart and budget_left() > 0:
                    candidate_restart = True
                    messages = concise_candidate(messages)
                    continue
                if variant == "verified" and transient and not candidate_retry and budget_left() > 0:
                    candidate_retry = True
                    messages = concise_candidate(messages)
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
            if code == checked_code:
                check, diagnostic = "CHECK_OK", ""
            else:
                checked_code = None
                checked = prechecked or check_draft(code, prompt, work, check_timeout, run_with_budget)
                prechecked = None
                attempts.extend(checked.attempts)
                code, check, diagnostic = checked.code, checked.status, checked.diagnostic
            status = check
            if check in COMPILER_ISSUES:
                break
            if check == "CHECK_OK" and verification is not None:
                checked_code = code
                status, log, counts = run_suite(work, verification["suite"], verify_timeout,
                                                run_with_budget, compiler_output)
                verification.update(status=status, counts=counts)
                attempts.append(Attempt(status, log, code, "verification"))
                if status == "VERIFY_TEST_COMPILE_ERROR" and verification["source"] == "model":
                    test_error = independent_test_errors(prompt, work, verification["suite"], log,
                                                         verify_timeout, run_with_budget, compiler_output)
                    if test_error and budget_left() > 0 and not suite_repaired:
                        suite_repaired = True
                        fixed_suite = prepare_suite(prompt, model, test_references, rounds, extract_code,
                                                    correction=(verification["generated_source"], test_error),
                                                    attempt_timeout=REVIEW_ATTEMPT_SECONDS if bounded else None)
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
                if (status == "VERIFY_TEST_FAIL" and verification["source"] == "model"
                        and budget_left() > 0 and (behavior_reviews == 0 or behavior_reviews == expectation_repairs == 1)):
                    behavior_reviews += 1
                    review = repair_messages(initial, code, status, diagnostic, failures, behavior_review=True)
                    fixed_suite, pending = review_behavior(
                        model, review, verification["generated_source"], log,
                        REVIEW_ATTEMPT_SECONDS if bounded else None)
                    if pending is not None and pending[1] == "REGENERATE_SUITE":
                        if suite_regenerated or budget_left() <= 0:
                            status = "VERIFY_DISAGREEMENT"
                            break
                        suite_regenerated = True
                        fresh = prepare_suite(prompt, model, test_references, rounds, extract_code, retry=True,
                                              attempt_timeout=TEST_RETRY_SECONDS if bounded else None)
                        if fresh["status"] != "READY":
                            status = fresh["status"]
                            break
                        fixed_suite, pending = fresh, None
                    if fixed_suite is not None:
                        if not suite_regenerated:
                            suite_repaired = True
                            expectation_repairs += 1
                        verification = fixed_suite
                        failures.clear()
                        pending = (code, None, False)
                        continue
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
    if (chosen is None and deadline is not None and time.monotonic() >= deadline
            and not any(call.status == "TIMEOUT" for call in model.calls[first_call:])):
        status = "SOLVE_TIMEOUT"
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
                    "solve_timeout": solve_timeout,
                    "jobs": jobs,
                    "initial_parallel": bool(initial_run and initial_run.draft is not None and initial_run.test_calls),
                    "early_compile": bool(initial_run and initial_run.checked),
                    "early_compile_repair": bool(initial_run and initial_run.repair_feedback),
                    "transport_retries": {"verification": int(test_retry), "candidate": int(candidate_retry)},
                    "attempt_restarts": {"verification": test_restart, "candidate": candidate_restart},
                    "suite_repaired": suite_repaired,
                    "suite_regenerated": suite_regenerated,
                    "behavior_reviewed": behavior_reviews > 0,
                    "expectation_repairs": expectation_repairs,
                    "reused_failures": sum(attempt.source == "memory" for attempt in attempts),
                    "rustdoc": {"status": status_docs, "rustc": rustc,
                                "runtime_version_override": runtime_rustdoc,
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
    parser.add_argument("--solve-timeout", type=positive, metavar="SEC",
                        help="shared wall-clock budget for model requests and local verification")
    parser.add_argument("--jobs", type=int, choices=(1, 2), default=DEFAULT_JOBS,
                        help="overlap independent test creation and drafting in verified mode")
    parser.add_argument("--no-rustdoc", action="store_true", help="skip local standard library documentation")
    parser.add_argument("--runtime-rustdoc", action="store_true",
                        help="explicitly use the judge toolchain's Rust version instead of the prompt version")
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
                                       jobs=args.jobs, solve_timeout=args.solve_timeout,
                                       runtime_rustdoc=args.runtime_rustdoc)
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
