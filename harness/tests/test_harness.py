"""Offline regressions for the public loop and the course-tool adapter."""

import io
import json
import os
import shutil
import sys
import tempfile
import time
import unittest
from contextlib import contextmanager
from hashlib import sha256
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Barrier, Event, Thread
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))
from evaluate import course_binaries, run_baseline, run_harness, scored_result, summary
from model import Call, Model, ModelError, metrics, read_stream
from rustdocs import Reference, select_references
from solve import BASE_SYSTEM, HARNESS, apply_edits, dependency_table, extract_code, run_tool, save_solution, solve


PROMPT = "Implement pub fn twice(x: i32) -> i32."
WRONG = "pub fn twice(x: i32) -> i32 { x }"
BROKEN = "pub fn twice(x: i32) -> i32 { missing(x) }"
RIGHT = "pub fn twice(x: i32) -> i32 { x * 2 }"
USAGE = {"prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15}
BEHAVIOR_SUITE = (
    "#[test] fn positive() { assert_eq!(task::twice(3), 6); }\n"
    "#[test] fn negative() { assert_eq!(task::twice(-3), -6); }\n"
)


@contextmanager
def fake_gateway(replies):
    requests = []
    responses = None if callable(replies) else iter(replies)

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass

        def do_POST(self):
            request = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            requests.append(request)
            status, content, finish = replies(request) if responses is None else next(responses)
            try:
                self.send_response(status)
                self.send_header("Content-Type", "text/event-stream" if finish == "trickle" else "application/json")
                self.end_headers()
                if finish == "trickle":
                    for _ in range(20):
                        self.wfile.write(b"x")
                        time.sleep(0.1)
                    return
                event = {"choices": [{"message": {"content": content}, "finish_reason": finish}], "usage": USAGE}
                self.wfile.write(json.dumps(event).encode())
            except OSError:
                pass  # The request worker may already have reached its deadline.

    with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
        thread = Thread(target=server.serve_forever, daemon=True)
        thread.start()
        env = {"MIMO_API_KEY": "test-key", "MIMO_BASE_URL": f"http://127.0.0.1:{server.server_port}/v1",
               "HARNESS_CONFIG": "", "MIMO_PROXY": "", "MIMO_HTTP_TIMEOUT_SECS": "5"}
        try:
            with patch.dict(os.environ, env):
                yield requests
        finally:
            server.shutdown()
            thread.join()


class ProtocolTests(unittest.TestCase):
    def test_sse_ignores_reasoning_and_records_final_usage(self):
        event = {"choices": [{"delta": {"reasoning_content": "private", "content": RIGHT}}]}
        final = {"choices": [{"delta": {}, "finish_reason": "stop"}]}
        data = b"".join(f"data: {json.dumps(item)}\r\n\r\n".encode()
                        for item in (event, final, {"usage": USAGE, "choices": []}))
        call = Call()
        self.assertEqual(read_stream(io.BytesIO(data + b"data: [DONE]\n\n"), call, time.monotonic() + 5), RIGHT)
        self.assertEqual(call.total_tokens, 15)
        self.assertEqual(call.finish_reason, "stop")

    def test_no_answer_and_http_failure_are_not_retried(self):
        with fake_gateway([(200, RIGHT, "length"), (429, None, None)]) as requests:
            model = Model()
            for message in ("finish_reason=length", "HTTP 429"):
                with self.assertRaisesRegex(ModelError, message):
                    model.ask([])
            self.assertEqual([call.status for call in model.calls], ["TOKEN_TRUNCATED", "API_ERROR"])
            self.assertEqual(metrics(model.calls)["total_tokens_reported_calls"], 1)
            self.assertEqual(len(requests), 2)

    def test_default_request_omits_max_tokens_and_uses_course_timeout(self):
        with fake_gateway([(200, RIGHT, "stop")]) as requests, patch.dict(
            os.environ, {"MIMO_MAX_TOKENS": "", "MIMO_HTTP_TIMEOUT_SECS": ""}
        ):
            model = Model()
            self.assertEqual(model.timeout, 300)
            model.ask([])
            self.assertNotIn("max_tokens", requests[0])

    def test_explicit_token_limit_is_forwarded(self):
        with fake_gateway([(200, RIGHT, "stop")]) as requests, patch.dict(os.environ, {"MIMO_MAX_TOKENS": "4096"}):
            Model().ask([])
            self.assertEqual(requests[0]["max_tokens"], 4096)

    def test_wall_deadline_distinguishes_course_and_diagnostic_limits(self):
        with fake_gateway([(200, "", "trickle"), (200, "", "trickle")]), patch.dict(
            os.environ, {"MIMO_HTTP_TIMEOUT_SECS": "1"}
        ):
            debug = Model()
            with self.assertRaises(ModelError):
                debug.ask([])
            self.assertEqual(debug.calls[-1].status, "CLIENT_TIMEOUT")
            with patch("model.COURSE_TIMEOUT", 1):
                official = Model()
                with self.assertRaises(ModelError):
                    official.ask([])
            self.assertEqual(official.calls[-1].status, "TIMEOUT")
            self.assertIsNone(official.calls[-1].finish_reason)

    def test_course_timeout_counts_against_score_even_if_a_candidate_passed(self):
        report = {"request_timeouts": 1}
        result = scored_result(report, "PASS", judge_verdict="PASS")
        self.assertEqual(result["verdict"], "TIMEOUT")
        self.assertEqual(result["judge_verdict"], "PASS")
        self.assertEqual(result["timeout_stage"], "request")

    def test_extract_fenced_rust_with_doc_comments(self):
        reply = "```rust\n/// ```text\n/// example\n/// ```\n" + RIGHT + "\n```"
        self.assertIn(RIGHT, extract_code(reply))

    def test_missing_tokens_do_not_show_as_zero(self):
        rows = [{"variant": "v0", "concept": "fixture", "verdict": "API_ERROR", **metrics([Call()])}]
        result = summary(rows)["v0"]
        self.assertIsNone(result["pass_rate"])
        self.assertIsNone(result["reported_tokens"])

    def test_pinned_dependencies_without_tomllib(self):
        prompt = '```toml\n[dependencies] # public versions\nmy-crate = "=1.2.3" # exact\n\n[package]\nname = "task"\n```'
        with patch("solve.tomllib", None):
            self.assertEqual(dependency_table(prompt), {"my-crate": "=1.2.3"})
            with self.assertRaises(ValueError):
                dependency_table(prompt.replace("=1.2.3", "1.2.3"))

    def test_only_matching_stable_apis_are_injected_for_target_version(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "std" / "sync").mkdir(parents=True)
            (root / "std" / "all.html").write_text(
                '<a href="sync/struct.Guard.html">Guard</a>', encoding="utf-8")
            (root / "std" / "sync" / "struct.Guard.html").write_text(
                '<section id="main-content"><section id="method.downgrade">'
                '<span title="Stable since Rust version 1.92.0"></span>'
                '<h4 class="code-header">pub fn downgrade(guard: Self) -&gt; ReadGuard</h4></section>'
                '<div class="docblock"><p>Retains the lock.</p></div></details>'
                '<section id="method.future_downgrade">'
                '<span title="Stable since Rust version 1.99.0"></span>'
                '<h4 class="code-header">pub fn future_downgrade(guard: Self)</h4></section>',
                encoding="utf-8")
            found = select_references(root, "In Rust 1.92 use std::sync::Guard for downgrade.")
            self.assertEqual([item.api for item in found], ["std::sync::Guard::downgrade"])
            self.assertIn("guard: Self", found[0].signature)
            self.assertEqual(found[0].description, "Retains the lock.")

    def test_rustdoc_context_preserves_prompt_and_can_be_disabled(self):
        reference = Reference("std::example::fresh", "pub fn fresh()", "1.98.0", "New API.", "")
        with fake_gateway([(200, RIGHT, "stop"), (200, RIGHT, "stop")]) as requests, patch(
            "solve.lookup", return_value=("USED", "rustc 1.98.1", [reference])
        ) as lookup:
            _, report, _ = solve(PROMPT, Model(), "full", 1, 30)
            _, disabled, _ = solve(PROMPT, Model(), "full", 1, 30, use_rustdoc=False)
            self.assertEqual(lookup.call_count, 1)
            self.assertIn("pub fn fresh()", requests[0]["messages"][0]["content"])
            self.assertEqual(requests[0]["messages"][1]["content"], PROMPT)
            self.assertNotIn("pub fn fresh()", requests[1]["messages"][0]["content"])
            self.assertEqual(report["rustdoc"]["status"], "USED")
            self.assertEqual(disabled["rustdoc"]["status"], "DISABLED")

    def test_submission_entry_point_writes_lib_rs(self):
        with tempfile.TemporaryDirectory() as temp, fake_gateway([(200, RIGHT, "stop")]):
            temp = Path(temp)
            bundle = temp / "独立提交 01"
            shutil.copytree(HARNESS / "src", bundle / "src", ignore=shutil.ignore_patterns("__pycache__"))
            work = temp / "助教工作目录"
            work.mkdir()
            if os.name == "nt":
                launcher = shutil.copy2(HARNESS / "solve.ps1", bundle)
                command = ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", launcher]
            else:
                launcher = shutil.copy2(HARNESS / "solve.sh", bundle)
                command = [launcher]
            can_verify = bool(shutil.which("cargo"))
            prompt = PROMPT
            if can_verify:
                prompt += "\n```rust,public-test\n" + BEHAVIOR_SUITE + "```\n"
            (work / "题面 示例.md").write_text(prompt, encoding="utf-8")
            output = work / "运行 结果"
            # This smoke test uses the caller's fake gateway; compiler children
            # inside the wrapper still use the solver's sanitized environment.
            env = os.environ.copy() | {"PYTHON": sys.executable}
            args = ["题面 示例.md", "运行 结果"]
            if not can_verify:
                args.extend(["--variant", "skill"])
            status, log = run_tool(command + args,
                                   work, 30, env=env)
            self.assertEqual(status, 0, log)
            self.assertEqual((output / "src" / "lib.rs").read_text().strip(), RIGHT)
            if can_verify:
                report = json.loads((output / "run.json").read_text(encoding="utf-8"))
                self.assertEqual((report["variant"], report["round_limit"], report["jobs"]), ("verified", 4, 2))
                self.assertEqual(report["output_check"], "BEHAVIOR_TESTS_PASS")


@unittest.skipUnless(shutil.which("cargo"), "requires Cargo")
class CourseToolTests(unittest.TestCase):
    def test_verified_stops_after_a_hard_timeout_even_with_a_retryable_peer(self):
        def reply(request):
            system = request["messages"][0]["content"]
            return (503, None, None) if "独立的 Rust 验证工程师" in system else (200, "", "trickle")

        with fake_gateway(reply), patch("model.COURSE_TIMEOUT", 1), patch.dict(
            os.environ, {"MIMO_HTTP_TIMEOUT_SECS": "1"}
        ):
            code, report, _ = solve(PROMPT, Model(), "verified", 4, 30, use_rustdoc=False, jobs=2)
        self.assertIsNone(code)
        self.assertEqual(report["requests"], 2)
        self.assertEqual(report["request_timeouts"], 1)
        self.assertEqual(report["status"], "TIMEOUT")
        self.assertEqual(report["transport_retries"], {"verification": 0, "candidate": 0})

    def test_course_baseline_relay_scores_request_timeout_as_a_failure(self):
        binaries = course_binaries(os.environ.get("CARGO", "cargo"), HARNESS / "target" / "rbench")
        with tempfile.TemporaryDirectory() as directory, fake_gateway([(200, "", "trickle")]), patch.dict(
            os.environ, {"MIMO_HTTP_TIMEOUT_SECS": "1", "MIMO_MAX_TOKENS": "none"}
        ), patch("model.COURSE_TIMEOUT", 1):
            root = Path(directory)
            task = root / "task"
            (task / "src").mkdir(parents=True)
            (task / "prompt.md").write_text(PROMPT, encoding="utf-8")
            result = run_baseline(Model(), task, root / "out", binaries["baseline"], 30)
        self.assertEqual(result["verdict"], "TIMEOUT")
        self.assertEqual(result["timeout_stage"], "request")
        self.assertEqual(result["request_timeouts"], 1)
        self.assertEqual(result["requests"], 1)
        groups = summary([result | {"variant": "v0", "concept": "fixture"}])
        self.assertEqual(groups["v0"]["pass_rate"], 0)

    def test_verified_repairs_a_test_error_reproduced_with_public_api_only(self):
        prompt = "Double the input.\n```rust\npub fn twice(x: i32) -> i32;\n```\n"
        invalid_suite = "#[test] fn sample() { assert_eq!(task::twice(3), Some(6)); }"
        with fake_gateway([(200, invalid_suite, "stop"), (200, RIGHT, "stop"),
                           (200, BEHAVIOR_SUITE, "stop")]) as requests:
            code, report, _ = solve(prompt, Model(), "verified", 3, 30, use_rustdoc=False)
        self.assertEqual(code.strip(), RIGHT)
        self.assertTrue(report["suite_repaired"])
        self.assertEqual(report["verification"]["counts"]["passed"], 2)
        self.assertEqual(len(requests), 3)
        correction = requests[2]["messages"]
        self.assertEqual(correction[2]["content"].strip(), invalid_suite)
        self.assertIn("mismatched types", correction[3]["content"])
        self.assertNotIn("x * 2", str(correction))

    def test_verified_retries_only_timed_out_test_generator_and_keeps_draft(self):
        def reply(request):
            system = request["messages"][0]["content"]
            if "独立的 Rust 验证工程师" not in system:
                return 200, RIGHT, "stop"
            if "本轮只写一个" in system:
                return 200, BEHAVIOR_SUITE, "stop"
            return 504, None, None

        with fake_gateway(reply) as requests:
            code, report, _ = solve(PROMPT, Model(), "verified", 3, 30, use_rustdoc=False, jobs=2)
        self.assertEqual(code.strip(), RIGHT)
        self.assertEqual(len(requests), 3)
        self.assertEqual(report["requests"], 3)
        self.assertEqual(report["transport_retries"], {"verification": 1, "candidate": 0})
        self.assertEqual(report["verification"]["counts"]["passed"], 2)
        self.assertEqual([call["status"] for call in report["calls"]], ["API_ERROR", "OK", "OK"])

    def test_verified_retries_only_timed_out_candidate_within_budget(self):
        def reply(request):
            system = request["messages"][0]["content"]
            if "独立的 Rust 验证工程师" in system:
                return 200, BEHAVIOR_SUITE, "stop"
            if "提交最小且完整的实现" in system:
                return 200, RIGHT, "stop"
            return 504, None, None

        with fake_gateway(reply):
            code, report, _ = solve(PROMPT, Model(), "verified", 2, 30, use_rustdoc=False, jobs=2)
            self.assertIsNone(code)
            self.assertEqual(report["requests"], 2)
            self.assertEqual(report["status"], "API_ERROR")
            code, report, _ = solve(PROMPT, Model(), "verified", 3, 30, use_rustdoc=False, jobs=2)
        self.assertEqual(code.strip(), RIGHT)
        self.assertEqual(report["requests"], 3)
        self.assertEqual(report["transport_retries"], {"verification": 0, "candidate": 1})
        self.assertEqual(report["verification"]["counts"]["passed"], 2)

    def test_generated_behavior_suite_can_use_portable_fixtures(self):
        suite = """
#[test]
fn checks_task_with_shared_test_primitives() {
    let scratch = harness_fixture::Scratch::new().unwrap();
    let first = scratch.open("same").unwrap();
    let second = scratch.open("same").unwrap();
    first.set_len(4).unwrap();
    assert_eq!(second.metadata().unwrap().len(), 4);
    assert!(scratch.open("../escape").is_err());
    let lock = std::sync::RwLock::new(0);
    harness_fixture::poison_write(&lock);
    assert!(lock.is_poisoned());
    assert_eq!(task::twice(3), 6);
}
"""
        with fake_gateway([(200, suite, "stop"), (200, RIGHT, "stop")]):
            code, report, _ = solve(PROMPT, Model(), "verified", 2, 30, use_rustdoc=False)
        self.assertEqual(code.strip(), RIGHT)
        self.assertEqual(report["verification"]["counts"]["passed"], 1)

    def test_verified_parallel_draft_and_suite_overlap_without_sharing_inputs(self):
        arrived = Barrier(2, timeout=3)

        def reply(request):
            arrived.wait()
            system = request["messages"][0]["content"]
            return (200, BEHAVIOR_SUITE if "独立的 Rust 验证工程师" in system else RIGHT, "stop")

        with fake_gateway(reply) as requests:
            code, report, _ = solve(PROMPT, Model(), "verified", 2, 30, use_rustdoc=False, jobs=2)
        self.assertEqual(code.strip(), RIGHT)
        self.assertTrue(report["initial_parallel"])
        self.assertEqual(report["requests"], 2)
        self.assertEqual(report["total_tokens"], 30)
        self.assertEqual(report["verification"]["counts"]["passed"], 2)
        self.assertEqual([request["messages"][1]["content"] for request in requests], [PROMPT, PROMPT])
        self.assertTrue(all(len(request["messages"]) == 2 for request in requests))

    def test_verified_parallel_transport_failure_cannot_publish_code(self):
        def reply(request):
            if "独立的 Rust 验证工程师" in request["messages"][0]["content"]:
                return 429, None, None
            return 200, RIGHT, "stop"

        with fake_gateway(reply):
            code, report, attempts = solve(PROMPT, Model(), "verified", 2, 30, use_rustdoc=False, jobs=2)
        self.assertIsNone(code)
        self.assertEqual(report["status"], "VERIFY_NO_SUITE")
        self.assertEqual([call["status"] for call in report["calls"]], ["API_ERROR", "OK"])
        self.assertEqual(attempts, [])

    def test_verified_repairs_a_draft_while_independent_tests_are_still_generating(self):
        repair_started = Event()
        suite_waited_for_repair = []
        edited = json.dumps([{"old": "missing(x)", "new": "x * 2"}])

        def reply(request):
            messages = request["messages"]
            if "独立的 Rust 验证工程师" in messages[0]["content"]:
                suite_waited_for_repair.append(repair_started.wait(4))
                return 200, BEHAVIOR_SUITE, "stop"
            if len(messages) > 2:
                repair_started.set()
                return 200, f"```rust-edit\n{edited}\n```", "stop"
            return 200, BROKEN, "stop"

        with fake_gateway(reply) as requests:
            code, report, _ = solve(PROMPT, Model(), "verified", 3, 30, use_rustdoc=False, jobs=2)
        self.assertIsNotNone(code, report)
        self.assertEqual(code.strip(), RIGHT)
        self.assertEqual(suite_waited_for_repair, [True])
        self.assertTrue(report["early_compile_repair"])
        self.assertEqual(len(requests), 3)
        self.assertIn("cannot find function `missing`", requests[-1]["messages"][-1]["content"])

    def test_failed_candidate_is_not_recompiled_on_an_identical_retry(self):
        with fake_gateway([(200, BROKEN, "stop"), (200, BROKEN, "stop"), (200, RIGHT, "stop")]) as requests:
            code, report, attempts = solve(PROMPT, Model(), "fast", 3, 30, use_rustdoc=False)
        self.assertEqual(code.strip(), RIGHT)
        self.assertEqual([attempt.status for attempt in attempts],
                         ["COMPILE_ERROR", "REPEATED_CANDIDATE", "CHECK_OK"])
        self.assertEqual(report["reused_failures"], 1)
        self.assertIn("完全相同", requests[-1]["messages"][-1]["content"])

    def test_repair_keeps_the_latest_diagnostic_and_older_failure_summary(self):
        other_wrong = BROKEN.replace("missing", "undefined")
        with fake_gateway([(200, BROKEN, "stop"), (200, other_wrong, "stop"), (200, RIGHT, "stop")]) as requests:
            code, _, _ = solve(PROMPT, Model(), "fast", 3, 30, use_rustdoc=False)
        self.assertEqual(code.strip(), RIGHT)
        self.assertEqual(requests[-1]["messages"][-2]["content"].strip(), other_wrong)
        feedback = requests[-1]["messages"][-1]["content"]
        self.assertIn("cannot find function `undefined`", feedback)
        old = feedback.split("此前失败的诊断摘要", 1)[1]
        self.assertIn("cannot find function `missing`", old)

    def test_invalid_edit_asks_for_complete_code_within_the_existing_budget(self):
        invalid = '```rust-edit\n[{"old": "not present", "new": "x"}]\n```'
        with fake_gateway([(200, BROKEN, "stop"), (200, invalid, "stop"),
                           (200, RIGHT, "stop")]) as requests:
            code, report, _ = solve(PROMPT, Model(), "fast", 3, 30, use_rustdoc=False)
        self.assertIsNotNone(code, report)
        self.assertEqual(code.strip(), RIGHT)
        self.assertIn("上次局部修改无法应用。请返回完整 lib.rs。", requests[-1]["messages"][-1]["content"])

    def test_verified_repairs_code_that_already_compiles(self):
        with tempfile.TemporaryDirectory() as directory, fake_gateway([(200, BEHAVIOR_SUITE, "stop"), (200, WRONG, "stop"),
                           (200, RIGHT, "stop")]) as requests:
            code, report, attempts = solve(PROMPT, Model(), "verified", 3, 30, use_rustdoc=False)
            self.assertIsNotNone(code, (report, [(item.status, item.diagnostic) for item in attempts]))
            self.assertEqual(code.strip(), RIGHT)
            self.assertEqual(report["requests"], 3)
            self.assertEqual(report["output_check"], "BEHAVIOR_TESTS_PASS")
            self.assertEqual(report["verification"]["counts"]["passed"], 2)
            self.assertEqual([item.status for item in attempts],
                             ["CHECK_OK", "VERIFY_TEST_FAIL", "CHECK_OK", "BEHAVIOR_TESTS_PASS"])
            self.assertEqual(requests[0]["messages"][1]["content"], PROMPT)
            self.assertNotIn("fn positive", str(requests[1]["messages"]))
            self.assertIn("test negative", str(requests[2]["messages"]))
            output = Path(directory)
            save_solution(output, code, report, attempts)
            self.assertEqual(sha256((output / "src" / "lib.rs").read_bytes()).hexdigest(),
                             report["verification"]["code_sha256"])

    def test_verified_corrects_a_generated_expectation_without_rewriting_correct_code(self):
        suite = BEHAVIOR_SUITE.replace("{ assert_eq!", "{\n    assert_eq!").replace("; }", ";\n}")
        incorrect_suite = suite.replace("twice(-3), -6", "twice(-3), -3")
        correction = f"```rust-test\n{suite}```"
        replies = [(200, incorrect_suite, "stop"), (200, RIGHT, "stop"), (200, correction, "stop")]
        with fake_gateway(replies) as requests:
            code, report, attempts = solve(PROMPT, Model(), "verified", 3, 30, use_rustdoc=False)
        self.assertIsNotNone(code, report)
        self.assertEqual(code.strip(), RIGHT)
        self.assertEqual(report["requests"], 3)
        self.assertTrue(report["suite_repaired"])
        self.assertEqual(report["verification"]["counts"]["passed"], 2)
        self.assertEqual([entry.status for entry in attempts if entry.source == "verification"],
                         ["VERIFY_TEST_FAIL", "BEHAVIOR_TESTS_PASS"])
        self.assertEqual(sum(entry.status == "CHECK_OK" for entry in attempts), 1)
        self.assertIn("twice(-3), -3", requests[-1]["messages"][-1]["content"])

    def test_verified_rejects_edits_to_passing_assertions(self):
        suite = (
            "#[test]\nfn sample() {\n"
            "    assert_eq!(task::twice(3), 6);\n"
            "    assert_eq!(task::twice(-3), -3);\n}\n"
        )
        edited = suite.replace("twice(3)", "twice(1 + 2)").replace("twice(-3), -3", "twice(-3), -6")
        correction = f"```rust-test\n{edited}```"
        with fake_gateway([(200, suite, "stop"), (200, RIGHT, "stop"), (200, correction, "stop")]):
            code, report, _ = solve(PROMPT, Model(), "verified", 4, 30, use_rustdoc=False)
        self.assertIsNone(code)
        self.assertEqual(report["status"], "VERIFY_DISAGREEMENT")
        self.assertFalse(report["suite_repaired"])

    def test_bounded_verified_restarts_both_slow_branches_in_parallel(self):
        retries = Barrier(2, timeout=3)
        seen = {"test": 0, "code": 0}

        def reply(request):
            is_test = "独立的 Rust 验证工程师" in request["messages"][0]["content"]
            role = "test" if is_test else "code"
            seen[role] += 1
            if seen[role] == 1:
                return 200, "", "trickle"
            retries.wait()
            return 200, BEHAVIOR_SUITE if is_test else RIGHT, "stop"

        with fake_gateway(reply), patch("solve.TEST_ATTEMPT_SECONDS", 1), patch(
            "solve.CANDIDATE_ATTEMPT_SECONDS", 1
        ):
            code, report, _ = solve(PROMPT, Model(), "verified", 4, 30,
                                    use_rustdoc=False, jobs=2, solve_timeout=10)
        self.assertIsNotNone(code, report)
        self.assertEqual(code.strip(), RIGHT)
        self.assertEqual(report["attempt_restarts"], {"verification": "ATTEMPT_TIMEOUT", "candidate": True})
        self.assertEqual(report["requests"], 4)
        self.assertEqual(report["request_timeouts"], 0)

    def test_verified_corrects_consecutive_failed_assertions_with_borrowed_literals(self):
        suite = (
            "#[test]\nfn sample() {\n    let value = task::twice(3);\n"
            "    assert_eq!(Some(&value), Some(&3));\n    assert_eq!(Some(value), Some(3));\n}\n"
        )
        replies = [(200, suite, "stop"), (200, RIGHT, "stop"),
                   (200, '```rust-test-edit\n{"5":"Some(&6)"}\n```', "stop"),
                   (200, '```rust-test-edit\n{"6":"Some(6)"}\n```', "stop")]
        with fake_gateway(replies):
            code, report, _ = solve(PROMPT, Model(), "verified", 4, 30, use_rustdoc=False)
        self.assertIsNotNone(code, report)
        self.assertEqual(code.strip(), RIGHT)
        self.assertEqual(report["expectation_repairs"], 2)
        self.assertEqual(report["verification"]["counts"]["passed"], 1)

    def test_bounded_verified_uses_spare_request_after_test_disconnect_and_timeout(self):
        test_calls = iter([(503, None, None), (200, "", "trickle"), (200, BEHAVIOR_SUITE, "stop")])

        def reply(request):
            if "独立的 Rust 验证工程师" in request["messages"][0]["content"]:
                return next(test_calls)
            return 200, RIGHT, "stop"

        with fake_gateway(reply), patch("solve.TEST_RETRY_SECONDS", 1):
            code, report, _ = solve(PROMPT, Model(), "verified", 4, 30,
                                    use_rustdoc=False, jobs=2, solve_timeout=10)
        self.assertIsNotNone(code, report)
        self.assertEqual(code.strip(), RIGHT)
        self.assertEqual(report["requests"], 4)
        self.assertEqual(report["attempt_restarts"]["verification"], "TRANSPORT_THEN_ATTEMPT_TIMEOUT")

    def test_verified_regenerates_bad_test_setup_without_showing_the_candidate(self):
        bad_suite = "#[test]\nfn sample() { assert_eq!(task::twice(5), 6); }"
        replies = [(200, bad_suite, "stop"), (200, RIGHT, "stop"),
                   (200, "REGENERATE_SUITE", "stop"), (200, BEHAVIOR_SUITE, "stop")]
        with fake_gateway(replies) as requests:
            code, report, _ = solve(PROMPT, Model(), "verified", 4, 30, use_rustdoc=False)
        self.assertIsNotNone(code, report)
        self.assertEqual(code.strip(), RIGHT)
        self.assertTrue(report["suite_regenerated"])
        self.assertEqual([msg["role"] for msg in requests[-1]["messages"]], ["system", "user"])
        self.assertEqual(requests[-1]["messages"][-1]["content"], PROMPT)
        self.assertNotIn(RIGHT, str(requests[-1]["messages"]))

    def test_solve_deadline_bounds_request_without_reporting_a_course_timeout(self):
        with fake_gateway([(200, "", "trickle")]) as requests:
            code, report, _ = solve(PROMPT, Model(), "skill", 1, 30, use_rustdoc=False, solve_timeout=1)
        self.assertIsNone(code)
        self.assertEqual(len(requests), 1)
        self.assertEqual(report["status"], "SOLVE_TIMEOUT")
        self.assertEqual(report["calls"][0]["status"], "SOLVE_TIMEOUT")
        self.assertEqual(report["request_timeouts"], 0)

    def test_verified_uses_public_tests_and_does_not_publish_failed_output(self):
        prompt = PROMPT + "\n```rust,public-test\n" + BEHAVIOR_SUITE + "```\n"
        with tempfile.TemporaryDirectory() as directory, fake_gateway([(200, WRONG, "stop")]) as requests:
            task = Path(directory)
            output = task / "out"
            (task / "prompt.md").write_text(prompt, encoding="utf-8")
            report = run_harness(Model(), task, output, "verified", 1, 30, "must-not-run", 30,
                                 use_rustdoc=False)
            self.assertEqual(report["verdict"], "UNVERIFIED")
            self.assertEqual(len(requests), 1)
            self.assertEqual(report["verification"]["source"], "prompt")
            self.assertEqual(report["status"], "VERIFY_TEST_FAIL")
            self.assertFalse((output / "src" / "lib.rs").exists())
            self.assertTrue((output / "verification.rs").is_file())

    def test_verified_rejects_an_ignored_suite(self):
        prompt = PROMPT + "\n```rust-test\n#[test] #[ignore] fn ignored() {}\n```\n"
        with fake_gateway([(200, RIGHT, "stop")]):
            candidate, report, _ = solve(prompt, Model(), "verified", 1, 30, use_rustdoc=False)
            self.assertIsNone(candidate)
            self.assertEqual(report["status"], "VERIFY_NO_CASES")
            self.assertEqual(report["verification"]["counts"]["ignored"], 1)

    def test_verified_stops_when_independent_test_generation_has_no_cases(self):
        with fake_gateway([(200, "fn helper() {}", "stop")]) as requests:
            candidate, report, _ = solve(PROMPT, Model(), "verified", 3, 30, use_rustdoc=False)
            self.assertIsNone(candidate)
            self.assertEqual(report["status"], "VERIFY_NO_SUITE")
            self.assertEqual(len(requests), 1)

    def test_fast_stops_on_first_compiling_draft(self):
        with fake_gateway([(200, RIGHT, "stop")]) as requests:
            code, report, _ = solve(PROMPT, Model(), "fast", 3, 30)
            self.assertEqual(code.strip(), RIGHT)
            self.assertEqual(report["output_check"], "CHECK_OK")
            self.assertEqual(len(requests), 1)

    def test_fast_accepts_a_compiler_suggestion_after_verification(self):
        draft = (
            "use std::sync::{RwLockReadGuard, RwLockWriteGuard};\n"
            "pub fn downgrade<'a, T>(g: RwLockWriteGuard<'a, T>) -> RwLockReadGuard<'a, T> {\n"
            "    // 保留 Unicode 注释，编译诊断使用字节偏移。\n"
            "    g.downgrade()\n"
            "}\n"
        )
        with fake_gateway([(200, draft, "stop")]) as requests:
            code, report, attempts = solve("Implement atomic write-lock downgrade.", Model(), "fast", 3, 30)
            self.assertIn("::downgrade(g)", code)
            self.assertEqual([item.source for item in attempts], ["model", "rustc"])
            self.assertEqual(report["local_repairs"], 1)
            self.assertEqual(len(requests), 1)

    def test_fast_falls_back_to_model_for_unrepairable_compile_error(self):
        with fake_gateway([(200, BROKEN, "stop"), (200, RIGHT, "stop")]) as requests:
            code, report, attempts = solve(PROMPT, Model(), "fast", 3, 30)
            self.assertEqual(code.strip(), RIGHT)
            self.assertEqual(report["local_repairs"], 0)
            self.assertEqual(len(requests), 2)
            self.assertEqual([item.status for item in attempts], ["COMPILE_ERROR", "CHECK_OK"])

    def test_conflicting_suggestions_are_not_applied(self):
        self.assertEqual(apply_edits("abc", [(0, 2, "a"), (1, 2, "x")]), "abc")
        self.assertEqual(apply_edits("abc", [(1, 1, "x"), (1, 1, "y")]), "abc")

    def test_official_v0_and_compile_repair_then_final_judge(self):
        binaries = course_binaries(os.environ.get("CARGO", "cargo"), HARNESS / "target" / "rbench")
        baseline, judge = binaries["baseline"], binaries["judge"]
        with tempfile.TemporaryDirectory() as temp, fake_gateway(
            [(200, WRONG, "stop"), (200, BROKEN, "stop"), (200, RIGHT, "stop"),
             (200, BROKEN, "stop")]
        ) as requests:
            temp = Path(temp)
            task = temp / "fixture"
            (task / "src").mkdir(parents=True)
            (task / "tests").mkdir()
            (task / "prompt.md").write_text(PROMPT, encoding="utf-8")
            (task / "Cargo.toml").write_text(
                '[package]\nname = "task"\nversion = "0.1.0"\nedition = "2021"\n', encoding="utf-8")
            (task / "src" / "lib.rs").write_text(RIGHT, encoding="utf-8")
            hidden = "#[test] fn hidden_fixture_marker() { assert_eq!(task::twice(3), 6); }"
            (task / "tests" / "hidden.rs").write_text(hidden, encoding="utf-8")
            model = Model()
            v0 = run_baseline(model, task, temp / "v0", baseline, 30)
            full = run_harness(model, task, temp / "full", "full", 3, 30, judge, 30)
            self.assertEqual((v0["verdict"], v0["requests"], v0["total_tokens"]), ("TEST_FAIL", 1, 15))
            self.assertEqual((full["verdict"], full["requests"], full["total_tokens"]), ("PASS", 3, 45))
            self.assertEqual([entry["check"] for entry in full["rounds"]],
                             ["COMPILE_ERROR", "CHECK_OK", "REPEATED_CANDIDATE"])
            self.assertEqual((temp / "full" / "src" / "lib.rs").read_text().strip(), RIGHT)
            self.assertEqual((task / "src" / "lib.rs").read_text(), RIGHT)
            self.assertFalse((task / "ai").exists())
            self.assertEqual(requests[0]["messages"][0]["content"], BASE_SYSTEM)
            self.assertEqual(requests[0]["messages"][1]["content"], PROMPT)
            self.assertIn("cannot find function", str(requests[2]["messages"]))
            self.assertNotIn("hidden_fixture_marker", str(requests))


if __name__ == "__main__":
    unittest.main()
