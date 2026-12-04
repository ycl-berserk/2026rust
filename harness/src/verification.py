"""Independent behavior tests derived from a public problem statement."""

import json
import os
import re
import subprocess
from hashlib import sha256
from pathlib import Path

from model import ModelError


PUBLIC_TEST = re.compile(r"^```(?:rust,public-test|rust-test)[ \t]*\n(.*?)^```[ \t]*$", re.M | re.S)
TEST_SUMMARY = re.compile(r"^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", re.M)
TEST_SYSTEM = (
    "你是独立的 Rust 验证工程师。仅依据题面写一个可执行的 Cargo 集成测试文件，"
    "只输出 Rust 源码。用 task:: 访问题面声明的公开接口。选择至少两个具体场景，"
    "覆盖正常输入与一个边界或错误路径，并把期望值从题面独立推导出来。"
    "优先用显式断言。避免测试未声明的行为、固定时序、外部网络、外部命令、unsafe、"
    "访问仓库和忽略测试。编写自包含的 #[test]，无需额外依赖。"
)
REPAIRABLE = {"VERIFY_TEST_FAIL", "VERIFY_TEST_COMPILE_ERROR"}


def prepare_suite(prompt, model, references, rounds, extract_code):
    public = PUBLIC_TEST.findall(prompt.replace("\r\n", "\n"))
    if public:
        suite = "\n".join(f"mod public_{index} {{\n{block}\n}}" for index, block in enumerate(public, 1))
        return {"status": "READY", "source": "prompt", "suite": suite}
    if rounds < 2:
        return {"status": "VERIFY_NO_BUDGET", "source": "model"}
    system = TEST_SYSTEM + ("\n\n" + references if references else "")
    try:
        reply = model.ask([{"role": "system", "content": system}, {"role": "user", "content": prompt}])
    except ModelError:
        return {"status": "VERIFY_NO_SUITE", "source": "model"}
    suite = extract_code(reply)
    if not suite or not re.search(r"#\[\s*test\s*\]", suite):
        return {"status": "VERIFY_NO_SUITE", "source": "model"}
    return {"status": "READY", "source": "model", "suite": "#![forbid(unsafe_code)]\n" + suite}


def run_suite(work, suite, timeout, run_tool, compiler_output):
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
