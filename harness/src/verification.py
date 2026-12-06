"""Independent behavior tests derived from a public problem statement."""

import json
import os
import re
import shutil
import subprocess
from hashlib import sha256
from pathlib import Path

from model import ModelError, SolveTimeout, retryable_call


PUBLIC_TEST = re.compile(r"^```(?:rust,public-test|rust-test)[ \t]*\n(.*?)^```[ \t]*$", re.M | re.S)
TEST_SUMMARY = re.compile(r"^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", re.M)
PUBLIC_API = re.compile(r"^```(?:rust|rs)[ \t]*\n(.*?)^```[ \t]*$", re.M | re.S)
DECLARATION = re.compile(r"\s*(?:use\s+[^;]+;|pub\s+(?:const\s+)?fn\s+[^{}]*?;(?=\s*(?:use\s|pub\s|\Z)))",
                         re.S)
TEST_ERROR = re.compile(
    r"^error\[(E\d+)\]: (.+)\n\s*--> tests[/\\]harness_behavior\.rs:(\d+):(\d+)", re.M
)
FAILED_ASSERTION = re.compile(r"panicked at tests[/\\]harness_behavior\.rs:(\d+):\d+")
LITERAL = r'(?:true|false|None|[-+]?\d[\d_]*|"(?:[^"\\]|\\.)*"|\'(?:[^\'\\]|\\.)\')'
EXPECTED_VALUE = re.compile(
    rf'^(\s*assert_eq!\(.*?,\s*)((?:Some\(\s*&?\s*{LITERAL}\s*\)|&?\s*{LITERAL}))(\s*\);\s*(?://.*)?)$'
)
TEST_SYSTEM = (
    "你是独立的 Rust 验证工程师。直接输出一到两个可运行的 Cargo #[test]，只输出 Rust 源码。"
    "每个测试选择一个最简单且题面直接给定语义的输入，只断言一个能覆盖该语义的结果。"
    "直接调用 task:: 的公开接口。若需要覆盖错误分支，保证测试输入确实触发该分支。"
    "优先核心行为和确定的边界；不推演实现，不测试未声明的行为、线程时序或平台差异。"
    "不使用网络、外部命令、unsafe 或忽略测试。"
)
FIXTURE_HINT = (
    "同文件已提供 harness_fixture::Scratch::new() 和 scratch.open(\"name\")，均返回 io::Result；"
    "open 可对同一文件获取独立可读写句柄，scratch.path() 返回目录路径。"
    "将 Scratch 先声明，使文件句柄先释放。也可调用 harness_fixture::poison_write(&lock)"
    "使 RwLock 确定性中毒。勿重新定义这些辅助项。"
)
FIXTURE = Path(__file__).with_name("test_fixture.rs")
REPAIRABLE = {"VERIFY_TEST_FAIL", "VERIFY_TEST_COMPILE_ERROR"}


def prepare_suite(prompt, model, references, rounds, extract_code, *, retry=False, correction=None,
                  attempt_timeout=None):
    public = PUBLIC_TEST.findall(prompt.replace("\r\n", "\n"))
    if public:
        suite = "\n".join(f"mod public_{index} {{\n{block}\n}}" for index, block in enumerate(public, 1))
        return {"status": "READY", "source": "prompt", "suite": suite}
    if rounds < 2:
        return {"status": "VERIFY_NO_BUDGET", "source": "model"}
    system = TEST_SYSTEM
    if re.search(r"File\b|RwLock\b|Mutex\b|文件|中毒", prompt):
        system += "\n" + FIXTURE_HINT
    if retry:
        system += "\n本轮只写一个最容易从题面确立的确定性行为测试。用最少的准备代码和一个断言。"
    if references:
        system += "\n\n" + references
    messages = [{"role": "system", "content": system}, {"role": "user", "content": prompt}]
    if correction is not None:
        previous, diagnostic = correction
        messages += [
            {"role": "assistant", "content": previous},
            {"role": "user", "content": (
                "同一测试对照题面声明的公开接口也无法编译。只修正测试代码中的类型、"
                "API 或语法用法，保留原有断言和覆盖场景。工具提供的 harness_fixture 模块会自动追加。"
                "\n\n" + diagnostic
            )},
        ]
    try:
        reply = model.ask(messages, attempt_timeout=attempt_timeout)
    except SolveTimeout:
        return {"status": "SOLVE_TIMEOUT", "source": "model"}
    except ModelError:
        call = model.calls[-1]
        status = call.status if call.status in {
            "TIMEOUT", "SOLVE_TIMEOUT", "CLIENT_TIMEOUT", "ATTEMPT_TIMEOUT", "TOKEN_TRUNCATED"
        } else "VERIFY_NO_SUITE"
        return {"status": status, "source": "model", "retryable": retryable_call(call)}
    return generated_suite(extract_code(reply))


def generated_suite(suite):
    if not suite or not re.search(r"#\[\s*test\s*\]", suite):
        return {"status": "VERIFY_NO_SUITE", "source": "model"}
    return {"status": "READY", "source": "model",
            "suite": "#![forbid(unsafe_code)]\n" + suite + "\n" + FIXTURE.read_text(encoding="utf-8"),
            "generated_source": suite}


def correct_failed_expectations(original, replacement, diagnostic):
    """Accept only literal expected-value edits at reported assertion locations."""
    original_lines = original.splitlines()
    replacement_lines = replacement.splitlines()
    if len(original_lines) != len(replacement_lines):
        return None
    # The generated source starts on line 2, after the unsafe-code attribute.
    failed_lines = {int(line) - 2 for line in FAILED_ASSERTION.findall(diagnostic)}
    edited = False
    for index, (before, after) in enumerate(zip(original_lines, replacement_lines)):
        if before == after:
            continue
        if index not in failed_lines:
            return None
        old_value, new_value = EXPECTED_VALUE.fullmatch(before), EXPECTED_VALUE.fullmatch(after)
        if not old_value or not new_value or (old_value[1], old_value[3]) != (new_value[1], new_value[3]):
            return None
        edited = True
    return generated_suite(replacement) if edited else None


def apply_expectation_edits(original, payload, diagnostic):
    try:
        proposed = json.loads(payload)
    except (ValueError, RecursionError):
        return None
    if not isinstance(proposed, dict) or not proposed:
        return None
    lines = original.splitlines()
    failing = set(FAILED_ASSERTION.findall(diagnostic))
    for number, value in proposed.items():
        if number not in failing or not isinstance(value, str) or "\n" in value or "\r" in value:
            return None
        index = int(number) - 2
        if not 0 <= index < len(lines):
            return None
        old = EXPECTED_VALUE.fullmatch(lines[index])
        if old is None:
            return None
        replacement = old[1] + value + old[3]
        new = EXPECTED_VALUE.fullmatch(replacement)
        if new is None or (old[1], old[3]) != (new[1], new[3]):
            return None
        lines[index] = replacement
    return correct_failed_expectations(original, "\n".join(lines) + "\n", diagnostic)


def run_suite(work, suite, timeout, run_tool, compiler_output, *, execute=True):
    """Build the integration tests, then bound the test binary's own runtime."""
    try:
        test = work / "tests" / "harness_behavior.rs"
        test.parent.mkdir(exist_ok=True)
        suite_bytes = suite.encode("utf-8")
        test.write_bytes(suite_bytes)
        # Keep each candidate's binary separate, including when Windows still holds
        # the preceding test executable open just after it has exited.
        build_id = sha256((work / "src" / "lib.rs").read_bytes() + b"\0" + suite_bytes).hexdigest()
        target = work / "target" / build_id[:16]
        status, build_log = run_tool(
            [os.environ.get("CARGO", "cargo"), "test", "--offline", "--no-run",
             "--test", "harness_behavior", "--target-dir", str(target),
             "--config", "profile.test.incremental=false", "--message-format=json"],
            work, timeout, limit=2_000_000,
        )
        if status:
            diagnostic, compiler_failed, _ = compiler_output(build_log)
            code_error = compiler_failed and "error: linking with" not in diagnostic
            outcome = "VERIFY_TEST_COMPILE_ERROR" if code_error else "VERIFY_ERROR"
            return outcome, diagnostic[:7000], {}
        if not execute:
            return "VERIFY_COMPILES", "", {}
        executable = test_executable(build_log, target)
        if executable is None:
            return "VERIFY_ERROR", "Cargo did not report a test executable in the temporary target directory.", {}
        status, result = run_tool([str(executable), "--test-threads=1", "--color", "never"], work, timeout, limit=7000)
        match = TEST_SUMMARY.search(result)
        if not match:
            return "VERIFY_ERROR", result, {}
        counts = dict(zip(("passed", "failed", "ignored"), map(int, match.groups())))
        if status or counts["failed"]:
            return "VERIFY_TEST_FAIL", result, counts
        if not counts["passed"] or counts["ignored"]:
            return "VERIFY_NO_CASES", result, counts
        return "BEHAVIOR_TESTS_PASS", result, counts
    except subprocess.TimeoutExpired:
        return "VERIFY_TIMEOUT", f"Behavior test compilation or execution exceeded {timeout}s.", {}
    except (OSError, ValueError) as error:
        return "VERIFY_ERROR", str(error), {}


def test_executable(log, target):
    for line in log.splitlines():
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if (event.get("reason") == "compiler-artifact" and event.get("executable")
                and event.get("target", {}).get("name") == "harness_behavior"
                and "test" in event["target"].get("kind", [])):
            executable = Path(event["executable"]).resolve()
            if executable.is_relative_to(target.resolve()) and executable.is_file():
                return executable
    return None


def public_api_stub(prompt):
    """Only stub fenced public free-function declarations with optional imports."""
    for source in PUBLIC_API.findall(prompt.replace("\r\n", "\n")):
        declarations = []
        position = 0
        source = source.strip()
        while position < len(source):
            match = DECLARATION.match(source, position)
            if not match:
                break
            declarations.append(match[0].strip())
            position = match.end()
        if position == len(source) and any(item.startswith("pub ") for item in declarations):
            return "\n".join(item if item.startswith("use ") else item[:-1] + " { unimplemented!() }"
                             for item in declarations)
    return None


def independent_test_errors(prompt, work, suite, diagnostic, timeout, run_tool, compiler_output):
    original_errors = set(TEST_ERROR.findall(diagnostic))
    stub = public_api_stub(prompt)
    if not original_errors or stub is None:
        return None
    try:
        probe = work / "public-api"
        (probe / "src").mkdir(parents=True, exist_ok=True)
        shutil.copyfile(work / "Cargo.toml", probe / "Cargo.toml")
        (probe / "src" / "lib.rs").write_text(stub, encoding="utf-8")
    except OSError:
        return None
    _, result, _ = run_suite(probe, suite, timeout, run_tool, compiler_output, execute=False)
    return result if original_errors & set(TEST_ERROR.findall(result)) else None
