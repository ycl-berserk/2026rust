use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::Path,
    process::{Command, Output},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc, Condvar, Mutex,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use serde_json::{json, Value};

const PROMPT: &str = "Return twice the input. Implement pub fn twice(n: i32) -> i32.";
const RIGHT: &str = "pub fn twice(n: i32) -> i32 { n * 2 }";
const CHECK: &str = "#[test]\nfn sample() { assert_eq!(task::twice(9), 18); }";
const WRONG_SETUP: &str = "#[test]\nfn wrong_setup() { assert_eq!(task::twice(9), 16); }";

enum Reply {
    Json(&'static str),
    Sse(&'static str),
    Events(Vec<Value>),
    Pulsed(usize),
    BadGateway,
    Delayed(Duration, &'static str),
    Slow,
}

struct Gateway {
    address: SocketAddr,
    requests: Arc<Mutex<Vec<Value>>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl Gateway {
    fn start(respond: impl Fn(&Value) -> Reply + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let (saved, quit) = (requests.clone(), stop.clone());
        let respond = Arc::new(respond);
        let worker = thread::spawn(move || {
            let mut connections = Vec::new();
            while !quit.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let (saved, respond) = (saved.clone(), respond.clone());
                        connections.push(thread::spawn(move || {
                            serve(stream, &saved, respond.as_ref())
                        }));
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5))
                    }
                    Err(error) => panic!("{error}"),
                }
            }
            for thread in connections {
                thread.join().unwrap();
            }
        });
        Self {
            address,
            requests,
            stop,
            worker: Some(worker),
        }
    }

    fn configure(&self, command: &mut Command) {
        command
            .env_remove("HARNESS_CONFIG")
            .env_remove("MIMO_PROXY")
            .env("MIMO_API_KEY", "fixture-key")
            .env("MIMO_BASE_URL", format!("http://{}/v1", self.address))
            .env("MIMO_MAX_TOKENS", "none")
            .env_remove("MIMO_MAX_COMPLETION_TOKENS")
            .env("MIMO_HTTP_TIMEOUT_SECS", "10")
            .env("CARGO_NET_OFFLINE", "true");
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        let joined = self.worker.take().unwrap().join();
        if !thread::panicking() {
            joined.unwrap();
        }
    }
}

fn serve(mut stream: TcpStream, requests: &Mutex<Vec<Value>>, respond: &impl Fn(&Value) -> Reply) {
    stream.set_nonblocking(false).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut reader = BufReader::new(&stream);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    assert!(line.starts_with("POST /v1/chat/completions"));
    let mut length = 0;
    loop {
        line.clear();
        reader.read_line(&mut line).unwrap();
        if line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().unwrap();
            }
        }
    }
    let mut bytes = vec![0; length];
    reader.read_exact(&mut bytes).unwrap();
    let request: Value = serde_json::from_slice(&bytes).unwrap();
    requests.lock().unwrap().push(request.clone());
    let as_json = |code: &str| {
        (
            "application/json",
            json!({
                "choices":[{"message":{"content":code},"finish_reason":"stop"}],
                "usage":{"prompt_tokens":7,"completion_tokens":5,"total_tokens":12}
            })
            .to_string(),
        )
    };
    let reply = respond(&request);
    if matches!(reply, Reply::BadGateway) {
        let _ = write!(
            stream,
            "HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
        return;
    }
    let (kind, body) = match reply {
        Reply::BadGateway => unreachable!(),
        Reply::Json(code) => as_json(code),
        Reply::Delayed(delay, code) => {
            thread::sleep(delay);
            as_json(code)
        }
        Reply::Sse(code) => {
            let one = json!({"choices":[{"delta":{"reasoning_content":"ignored","content":code}}]});
            let two = json!({"choices":[{"delta":{},"finish_reason":"stop"}],
                "usage":{"prompt_tokens":9,"completion_tokens":6,"total_tokens":15,"completion_tokens_details":{"reasoning_tokens":2}}});
            (
                "text/event-stream",
                format!("data: {one}\r\n\r\ndata: {two}\r\n\r\ndata: [DONE]\r\n\r\n"),
            )
        }
        Reply::Events(events) => (
            "text/event-stream",
            events
                .into_iter()
                .map(|event| format!("data: {event}\r\n\r\n"))
                .collect::<String>()
                + "data: [DONE]\r\n\r\n",
        ),
        Reply::Slow => {
            thread::sleep(Duration::from_millis(1500));
            ("application/json", "{}".to_owned())
        }
        Reply::Pulsed(pulses) => {
            let thinking = json!({"choices":[{"delta":{"reasoning_content":"working "}}]});
            let pulse = format!("data: {thinking}\r\n\r\n");
            let finish = json!({"choices":[{"delta":{"content":RIGHT},"finish_reason":"stop"}]});
            let end = format!("data: {finish}\r\n\r\ndata: [DONE]\r\n\r\n");
            let length = pulses * pulse.len() + end.len();
            if write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n").is_err() { return; }
            for _ in 0..pulses {
                if stream.write_all(pulse.as_bytes()).is_err() {
                    return;
                }
                thread::sleep(Duration::from_millis(450));
            }
            let _ = stream.write_all(end.as_bytes());
            return;
        }
    };
    let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}

fn solve_locally(gateway: &Gateway, work: &Path, prompt: &str, flags: &[&str]) -> (Output, Value) {
    let path = work.join("题 面.md");
    let out = work.join("测 试结果");
    fs::write(&path, prompt).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_solve"));
    gateway.configure(&mut command);
    let result = command
        .current_dir(work)
        .arg(&path)
        .arg(&out)
        .arg("--no-rustdoc")
        .args(flags)
        .output()
        .unwrap();
    let report = fs::read(out.join("run.json"))
        .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&result.stderr)));
    (result, serde_json::from_slice(&report).unwrap())
}

#[test]
fn cargo_binary_accepts_public_tests_and_streaming_in_unicode_paths() {
    let gateway = Gateway::start(|_| Reply::Sse(RIGHT));
    let temp = tempfile::tempdir().unwrap();
    let prompt = format!("{PROMPT}\n```rust-test\n{CHECK}\n```\n");
    let (result, report) = solve_locally(&gateway, temp.path(), &prompt, &["--rounds", "1"]);
    assert!(result.status.success(), "{report}");
    assert_eq!(report["verification"]["source"], "prompt");
    assert_eq!(report["verification"]["counts"]["passed"], 1);
    assert_eq!(report["calls"][0]["reasoning_tokens"], 2);
    assert_eq!(
        fs::read_to_string(temp.path().join("测 试结果/src/lib.rs"))
            .unwrap()
            .trim(),
        RIGHT
    );
    let requests = gateway.requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0]["thinking"]["type"], "enabled");
    assert!(requests[0].get("max_tokens").is_none());
}

#[test]
fn audit_repairs_a_float_tuple_assertion_without_approving_bad_code() {
    const SOURCE: &str =
        "pub fn pair_sum(x: (f64, f64), y: (f64, f64)) -> (f64, f64) { (x.0 + y.0, x.1 + y.1) }";
    const BROKEN: &str =
        "pub fn pair_sum(x: (f64, f64), y: (f64, f64)) -> (f64, f64) { (x.0 - y.0, x.1 - y.1) }";
    const SUITE: &str = "#[test]\nfn sums_pair() {\n    assert_eq!(task::pair_sum((1.0, -2.0), (1.0, -2.0)), (1.5, 2.0));\n}\n";
    for good in [true, false] {
        let gateway = Gateway::start(move |body| {
            let messages = body["messages"].as_array().unwrap();
            if messages[0]["content"]
                .as_str()
                .unwrap()
                .contains("独立的 Rust 验证工程师")
            {
                return Reply::Json(SUITE);
            }
            if messages.len() > 2 {
                assert!(messages.last().unwrap()["content"]
                    .as_str()
                    .unwrap()
                    .contains("harness_behavior.rs:4:"));
                return Reply::Json("```rust-test-edit\n{\"4\":\"(2.0, -4.0)\"}\n```");
            }
            Reply::Json(if good { SOURCE } else { BROKEN })
        });
        let temp = tempfile::tempdir().unwrap();
        let (result, report) = solve_locally(
            &gateway,
            temp.path(),
            "Implement pair_sum as component-wise addition.",
            &["--jobs", "1", "--rounds", "3"],
        );
        assert_eq!(result.status.success(), good, "{report}");
        assert_eq!(report["expectation_repairs"], 1);
        assert_eq!(
            report["status"],
            if good {
                "BEHAVIOR_TESTS_PASS"
            } else {
                "VERIFY_TEST_FAIL"
            }
        );
    }
}

#[test]
fn audit_repairs_a_multiline_map_expectation_without_accepting_wrong_counts() {
    const CORRECT: &str = r#"pub fn count(text: &str) -> std::collections::HashMap<&str, usize> {
    let mut result = std::collections::HashMap::new();
    for word in text.split_whitespace() {
        *result.entry(word).or_insert(0) += 1;
    }
    result
}"#;
    const INCORRECT: &str = r#"pub fn count(_: &str) -> std::collections::HashMap<&str, usize> {
    std::collections::HashMap::from([("hello", 4), ("world", 1)])
}"#;
    const SUITE: &str = r#"use std::collections::HashMap;
fn expected<'a>(pairs: &[(&'a str, usize)]) -> HashMap<&'a str, usize> {
    pairs.iter().copied().collect()
}
#[test]
fn counts_from_input() {
    let got = task::count("hello world hello");
    assert_eq!(
        got,
        expected(&[("hello", 3), ("world", 1)])
    );
}"#;
    const EDIT: &str = r#"rust-test-edit
{"9":"expected(&[(\"hello\", 2), (\"world\", 1)])"}"#;
    const EDIT_WITH_COMMENTARY: &str = concat!(
        "Recounted the fixture.\n```rust-test-edit\n",
        r#"{"9":"expected(&[(\"hello\", 2), (\"world\", 1)])"}"#,
        "\n```"
    );

    for (candidate, correct) in [(CORRECT, true), (INCORRECT, false)] {
        let gateway = Gateway::start(move |body| {
            let messages = body["messages"].as_array().unwrap();
            if messages[0]["content"]
                .as_str()
                .unwrap()
                .contains("独立的 Rust 验证工程师")
            {
                Reply::Json(SUITE)
            } else if messages.len() > 2 {
                Reply::Json(if correct { EDIT } else { EDIT_WITH_COMMENTARY })
            } else {
                Reply::Json(candidate)
            }
        });
        let temp = tempfile::tempdir().unwrap();
        let (result, report) = solve_locally(
            &gateway,
            temp.path(),
            "Implement count to count whitespace-separated words in a string.",
            &["--jobs", "1", "--rounds", "3"],
        );
        assert_eq!(result.status.success(), correct, "{report}");
        assert_eq!(report["expectation_repairs"], 1);
        assert_eq!(
            report["verification"]["status"],
            if correct {
                "BEHAVIOR_TESTS_PASS"
            } else {
                "VERIFY_TEST_FAIL"
            }
        );
    }
}

#[test]
fn an_independent_fixture_assertion_is_removed_without_a_model_round() {
    const SUITE: &str = r#"
use std::collections::HashMap;
use task::twice;

fn expected(pairs: &[(i32, i32)]) -> HashMap<i32, i32> {
    pairs.iter().copied().collect()
}

#[test]
fn verifies_candidate_and_contains_a_bad_fixture_total() {
    let want = expected(&[(2, 4), (3, 6)]);
    for (&input, &answer) in &want {
        assert_eq!(twice(input), answer);
    }
    let total: i32 = want.values().sum();
    assert_eq!(total, 11);
}
"#;
    for (candidate, correct) in [(RIGHT, true), ("pub fn twice(n: i32) -> i32 { n }", false)] {
        let gateway = Gateway::start(move |body| {
            let system = body["messages"][0]["content"].as_str().unwrap();
            if system.contains("独立的 Rust 验证工程师") {
                Reply::Json(SUITE)
            } else {
                Reply::Json(candidate)
            }
        });
        let temp = tempfile::tempdir().unwrap();
        let (result, report) = solve_locally(
            &gateway,
            temp.path(),
            PROMPT,
            &["--jobs", "1", "--rounds", "2"],
        );
        assert_eq!(result.status.success(), correct, "{report}");
        assert_eq!(report["requests"], 2);
        assert_eq!(report["local_test_repairs"], u8::from(correct));
        assert_eq!(
            report["status"],
            if correct {
                "BEHAVIOR_TESTS_PASS"
            } else {
                "VERIFY_TEST_FAIL"
            }
        );
    }
}

#[test]
fn generated_test_replacement_is_blind_and_candidates_are_revalidated() {
    for audit_reply in [
        "REGENERATE_SUITE",
        "```text\nThe test input needs review.\n```",
    ] {
        let gateway = Gateway::start(move |body| {
            let messages = body["messages"].as_array().unwrap();
            let system = messages[0]["content"].as_str().unwrap();
            if messages.len() > 2 {
                assert!(messages.last().unwrap()["content"]
                    .as_str()
                    .unwrap()
                    .contains("REGENERATE_SUITE"));
                Reply::Json(audit_reply)
            } else if system.contains("本轮只写一个") {
                assert_eq!(messages[1]["content"], PROMPT);
                assert!(!body.to_string().contains(RIGHT));
                Reply::Json(CHECK)
            } else if system.contains("独立的 Rust 验证工程师") {
                Reply::Json(WRONG_SETUP)
            } else {
                Reply::Json(RIGHT)
            }
        });
        let temp = tempfile::tempdir().unwrap();
        let (result, report) = solve_locally(&gateway, temp.path(), PROMPT, &["--jobs", "2"]);
        assert!(result.status.success(), "{report}");
        assert_eq!(report["requests"], 4);
        assert_eq!(report["suite_regenerated"], true);
        assert_eq!(report["verification"]["counts"]["passed"], 1);
    }
}

#[test]
fn failed_generated_test_recovery_delivers_only_the_checked_candidate() {
    for (fail_audit, delayed, expected_status, requests) in [
        (true, false, "API_ERROR", 3),
        (false, false, "API_ERROR", 4),
        (false, true, "CLIENT_TIMEOUT", 4),
    ] {
        let gateway = Gateway::start(move |body| {
            let messages = body["messages"].as_array().unwrap();
            let system = messages[0]["content"].as_str().unwrap();
            if messages.len() > 2 {
                return if fail_audit {
                    Reply::BadGateway
                } else {
                    Reply::Json("REGENERATE_SUITE")
                };
            }
            if system.contains("本轮只写一个") {
                assert!(!fail_audit);
                return if delayed {
                    Reply::Delayed(Duration::from_millis(10_500), CHECK)
                } else {
                    Reply::BadGateway
                };
            }
            if system.contains("独立的 Rust 验证工程师") {
                Reply::Json(WRONG_SETUP)
            } else {
                Reply::Json(RIGHT)
            }
        });
        let temp = tempfile::tempdir().unwrap();
        let (result, report) = solve_locally(
            &gateway,
            temp.path(),
            PROMPT,
            &["--jobs", "1", "--rounds", "4", "--solve-timeout", "90"],
        );
        assert!(result.status.success(), "{report}");
        assert_eq!(report["requests"], requests);
        assert_eq!(report["status"], "GENERATED_TESTS_SKIPPED");
        assert_eq!(report["output_check"], "CHECK_OK");
        assert_eq!(report["verification"]["mode"], "compile_only");
        assert_eq!(report["verification"]["status"], "VERIFY_TEST_FAIL");
        assert_eq!(
            report["verification"]["fallback_request_status"],
            expected_status
        );
        let output = fs::read_to_string(temp.path().join("测 试结果/src/lib.rs")).unwrap();
        assert_eq!(output.trim(), RIGHT);
    }
}

#[test]
fn two_independently_broken_generated_tests_allow_a_compiled_candidate() {
    let gateway = Gateway::start(|body| {
        let messages = body["messages"].as_array().unwrap();
        if !messages[0]["content"]
            .as_str()
            .unwrap()
            .contains("独立的 Rust 验证工程师")
        {
            return Reply::Json(RIGHT);
        }
        if messages.len() == 2 {
            Reply::Json(
                "#[test] fn first() { let x: String = task::twice(1); assert_eq!(x, \"a\"); }",
            )
        } else {
            assert_eq!(messages[2]["role"], "assistant");
            assert!(messages[2]["content"].as_str().unwrap().contains("first"));
            assert!(!body.to_string().contains(RIGHT));
            Reply::Json(
                "#[test] fn second() { let x: Vec<i32> = task::twice(1); assert_eq!(x, vec![2]); }",
            )
        }
    });
    let temp = tempfile::tempdir().unwrap();
    let prompt = format!("{PROMPT}\n```rust\npub fn twice(n: i32) -> i32;\n```\n");
    let (result, report) = solve_locally(&gateway, temp.path(), &prompt, &["--jobs", "1"]);
    assert!(result.status.success(), "{report}");
    assert_eq!(report["status"], "GENERATED_TESTS_SKIPPED");
    assert_eq!(report["output_check"], "CHECK_OK");
    assert_eq!(report["verification"]["mode"], "compile_only");
    assert_eq!(report["verification"]["generated_test_failures"], 2);
    assert_eq!(report["requests"], 3);
    assert_eq!(
        fs::read_to_string(temp.path().join("测 试结果/src/lib.rs"))
            .unwrap()
            .trim(),
        RIGHT
    );
}

#[test]
fn default_budget_allows_test_repair_after_two_tool_turns() {
    let gateway = Gateway::start(|body| {
        let messages = body["messages"].as_array().unwrap();
        if messages[0]["content"]
            .as_str()
            .unwrap()
            .contains("独立的 Rust 验证工程师")
        {
            return if messages.len() == 2 {
                Reply::Json(
                    "#[test] fn bad() { let x: String = task::twice(1); assert_eq!(x, \"a\"); }",
                )
            } else {
                Reply::Json(CHECK)
            };
        }
        if messages.len() >= 6 {
            return Reply::Json(RIGHT);
        }
        Reply::Events(vec![
            json!({"choices":[{"finish_reason":"tool_calls","delta":{"tool_calls":[{
                "index":0,"id":format!("check-{}", messages.len()),"type":"function",
                "function":{"name":"exec","arguments":json!({"operation":"cargo_check","source":RIGHT}).to_string()}
            }]}}]}),
        ])
    });
    let temp = tempfile::tempdir().unwrap();
    let prompt = format!("{PROMPT}\n```rust\npub fn twice(n: i32) -> i32;\n```\n");
    let (result, report) = solve_locally(&gateway, temp.path(), &prompt, &["--jobs", "1"]);
    assert!(result.status.success(), "{report}");
    assert_eq!(report["round_limit"], 12);
    assert_eq!(report["tool_executions"], 2);
    assert_eq!(report["requests"], 5);
    assert_eq!(report["suite_repaired"], true);
    assert_eq!(report["output_check"], "BEHAVIOR_TESTS_PASS");
}

#[test]
fn native_cargo_tool_replays_the_original_streamed_assistant_message() {
    const REASONING: &str = "  先检查\r\n把握边界。  ";
    let gateway = Gateway::start(|body| {
        let messages = body["messages"].as_array().unwrap();
        if messages.len() == 2 {
            assert_eq!(body["tools"][0]["function"]["name"], "exec");
            let args = json!({"operation":"cargo_test","source":RIGHT}).to_string();
            let (first, last) = args.split_at(19);
            Reply::Events(vec![
                json!({"choices":[{"delta":{"content":null,"reasoning_content":"  先检查\r\n",
                    "tool_calls":[{"index":0,"id":"cargo-1","type":"function","function":{"name":"exec","arguments":first}}]}}]}),
                json!({"choices":[{"delta":{"reasoning_content":"把握边界。  ",
                    "tool_calls":[{"index":0,"type":"function","function":{"arguments":last}}]}}]}),
                json!({"choices":[{"delta":{},"finish_reason":"tool_calls"}]}),
                json!({"choices":[],"usage":{"prompt_tokens_details":{"cached_tokens":128}}}),
            ])
        } else {
            assert_eq!(messages[2]["role"], "assistant");
            assert!(messages[2]["content"].is_null());
            assert_eq!(messages[2]["reasoning_content"], REASONING);
            assert_eq!(messages[2]["tool_calls"][0]["type"], "function");
            assert_eq!(messages[2]["tool_calls"][0]["id"], "cargo-1");
            assert_eq!(messages[3]["role"], "tool");
            assert_eq!(messages[3]["tool_call_id"], "cargo-1");
            let result: Value =
                serde_json::from_str(messages[3]["content"].as_str().unwrap()).unwrap();
            assert_eq!(result["status"], "BEHAVIOR_TESTS_PASS");
            Reply::Json(RIGHT)
        }
    });
    let temp = tempfile::tempdir().unwrap();
    let prompt = format!("{PROMPT}\n```rust-test\n{CHECK}\n```\n");
    let (result, report) = solve_locally(&gateway, temp.path(), &prompt, &["--rounds", "2"]);
    assert!(result.status.success(), "{report}");
    assert_eq!(report["tool_executions"], 1);
    assert_eq!(report["cached_tokens"], 128);
    assert!(!report.to_string().contains("先检查"));
}

#[test]
fn generated_suite_covers_combined_interfaces_and_repairs_fixture_locally() {
    const BOTH: &str =
        "pub fn twice(n: i32) -> i32 { n * 2 }\npub fn offset(n: i32) -> i32 { n + 1 }";
    const FIXTURE_TEST: &str = r#"
        #[test]
        fn combined() {
            let scratch = harness_fixture::Scratch::new();
            let file = scratch.open("sample").unwrap();
            assert_eq!((task::twice(9), task::offset(9), file.metadata().unwrap().len()), (18, 10, 0));
        }"#;
    let test_calls = AtomicUsize::new(0);
    let gateway = Gateway::start(move |body| {
        let system = body["messages"][0]["content"].as_str().unwrap();
        if !system.contains("独立的 Rust 验证工程师") {
            return Reply::Json(BOTH);
        }
        assert!(system.contains("offset、twice"));
        if test_calls.fetch_add(1, Ordering::Relaxed) == 0 {
            Reply::Json(CHECK)
        } else {
            Reply::Json(FIXTURE_TEST)
        }
    });
    let temp = tempfile::tempdir().unwrap();
    let prompt = format!("Use Rust File fixtures. {PROMPT}\n```rust\npub fn twice(n: i32) -> i32;\npub fn offset(n: i32) -> i32;\n```\n");
    let (result, report) = solve_locally(&gateway, temp.path(), &prompt, &["--jobs", "1"]);
    assert!(result.status.success(), "{report}");
    assert_eq!(report["requests"], 3);
    assert_eq!(
        report["local_test_repairs"],
        1,
        "{report}\n{}",
        fs::read_to_string(temp.path().join("测 试结果/check-2.txt")).unwrap_or_default()
    );
    assert_eq!(report["output_check"], "BEHAVIOR_TESTS_PASS");
}

#[test]
fn tool_markup_is_recovered_without_compiling_or_executing_it() {
    let gateway = Gateway::start(|body| {
        let messages = body["messages"].as_array().unwrap();
        if messages.len() == 2 {
            assert!(body.get("tools").is_some());
            Reply::Events(vec![json!({"choices":[{"finish_reason":"tool_calls",
                "delta":{"content":"<tool_call><function=exec><parameter=source>broken</parameter></tool_call>",
                "reasoning_content":"preserve this"}}]})])
        } else {
            assert!(body.get("tools").is_none());
            assert_eq!(messages[2]["reasoning_content"], "preserve this");
            assert!(messages[3]["content"]
                .as_str()
                .unwrap()
                .contains("完整且可编译"));
            Reply::Json(RIGHT)
        }
    });
    let temp = tempfile::tempdir().unwrap();
    let prompt = format!("{PROMPT}\n```rust-test\n{CHECK}\n```\n");
    let (result, report) = solve_locally(&gateway, temp.path(), &prompt, &[]);
    assert!(result.status.success(), "{report}");
    assert_eq!(report["requests"], 2);
    assert_eq!(report["tool_executions"], 0);
    assert_eq!(report["tool_markup_recovered"], true);
    assert!(report["rounds"]
        .as_array()
        .unwrap()
        .iter()
        .all(|attempt| attempt["check"] != "COMPILE_ERROR"));
}

#[test]
fn cargo_check_tool_can_finish_before_independent_test_generation() {
    let followup = Arc::new((Mutex::new(false), Condvar::new()));
    let gate = followup.clone();
    let gateway = Gateway::start(move |body| {
        let messages = body["messages"].as_array().unwrap();
        let (ready, signal) = gate.as_ref();
        if messages[0]["content"]
            .as_str()
            .unwrap()
            .contains("独立的 Rust 验证工程师")
        {
            let (ready, _) = signal
                .wait_timeout_while(ready.lock().unwrap(), Duration::from_secs(5), |ready| {
                    !*ready
                })
                .unwrap();
            assert!(*ready, "tool follow-up waited for the test generator");
            Reply::Json(CHECK)
        } else if messages.len() == 2 {
            Reply::Events(vec![
                json!({"choices":[{"finish_reason":"tool_calls","delta":{"tool_calls":[{
                    "index":0,"id":"early-check","type":"function","function":{"name":"exec",
                        "arguments":json!({"operation":"cargo_check","source":RIGHT}).to_string()}
                }]}}]}),
            ])
        } else {
            assert_eq!(messages[3]["tool_call_id"], "early-check");
            let result: Value =
                serde_json::from_str(messages[3]["content"].as_str().unwrap()).unwrap();
            assert_eq!(result["status"], "CHECK_OK");
            *ready.lock().unwrap() = true;
            signal.notify_one();
            Reply::Json(RIGHT)
        }
    });
    let temp = tempfile::tempdir().unwrap();
    let (result, report) = solve_locally(&gateway, temp.path(), PROMPT, &["--rounds", "4"]);
    assert!(result.status.success(), "{report}");
    assert_eq!(report["tool_executions"], 1);
    assert_eq!(report["requests"], 3);
}

#[test]
fn generated_integration_test_import_is_fixed_without_a_model_round() {
    let gateway = Gateway::start(|body| {
        let system = body["messages"][0]["content"].as_str().unwrap();
        if system.contains("独立的 Rust 验证工程师") {
            return Reply::Json("#[test]\nfn check() {\n    use crate::task::twice;\n    assert_eq!(twice(9), 18);\n}");
        }
        Reply::Json(RIGHT)
    });
    let temp = tempfile::tempdir().unwrap();
    let (result, report) = solve_locally(&gateway, temp.path(), PROMPT, &["--jobs", "1"]);
    assert!(result.status.success(), "{report}");
    assert_eq!(report["local_test_repairs"], 1);
    assert_eq!(report["requests"], 2);
    assert_eq!(report["output_check"], "BEHAVIOR_TESTS_PASS");
}

#[test]
fn only_idle_candidate_streams_are_retried() {
    for idle in [true, false] {
        let seen = AtomicUsize::new(0);
        let gateway = Gateway::start(move |body| {
            let index = seen.fetch_add(1, Ordering::Relaxed);
            if !idle {
                assert_eq!(index, 0);
                return Reply::Pulsed(3);
            }
            if index == 0 {
                return Reply::Delayed(Duration::from_millis(1800), RIGHT);
            }
            assert_eq!(index, 1);
            assert!(body.get("tools").is_none());
            Reply::Delayed(Duration::from_millis(1200), RIGHT)
        });
        let temp = tempfile::tempdir().unwrap();
        let prompt = format!("{PROMPT}\n```rust-test\n{CHECK}\n```");
        let (result, report) = solve_locally(
            &gateway,
            temp.path(),
            &prompt,
            &["--solve-timeout", "30", "--candidate-idle-timeout", "1"],
        );
        assert!(result.status.success(), "{report}");
        assert_eq!(report["requests"], if idle { 2 } else { 1 });
        assert_eq!(
            report["calls"][0]["status"],
            if idle { "UPSTREAM_IDLE" } else { "OK" }
        );
        assert_eq!(report["transport_retries"]["candidate"], u8::from(idle));
        assert!(
            report["calls"].as_array().unwrap().last().unwrap()["response_bytes"]
                .as_u64()
                .unwrap()
                > 0
        );
    }
}

#[test]
fn reasoning_only_candidate_restarts_with_native_tools_available() {
    let seen = AtomicUsize::new(0);
    let gateway = Gateway::start(move |body| {
        assert_eq!(body["tools"][0]["function"]["name"], "exec");
        if seen.fetch_add(1, Ordering::Relaxed) == 0 {
            return Reply::Pulsed(4);
        }
        assert!(
            body["messages"].as_array().unwrap().last().unwrap()["content"]
                .as_str()
                .unwrap()
                .contains("缩短推理")
        );
        Reply::Json(RIGHT)
    });
    let temp = tempfile::tempdir().unwrap();
    let prompt = format!("{PROMPT}\n```rust-test\n{CHECK}\n```");
    let (result, report) = solve_locally(
        &gateway,
        temp.path(),
        &prompt,
        &[
            "--solve-timeout",
            "120",
            "--candidate-reasoning-timeout",
            "1",
        ],
    );
    assert!(result.status.success(), "{report}");
    assert_eq!(report["requests"], 2);
    assert_eq!(report["calls"][0]["status"], "REASONING_ONLY");
    assert_eq!(report["output_check"], "BEHAVIOR_TESTS_PASS");
}

#[test]
fn reasoning_only_after_exec_retries_with_exec_still_available() {
    let seen = AtomicUsize::new(0);
    let gateway = Gateway::start(move |body| {
        assert_eq!(body["tools"][0]["function"]["name"], "exec");
        match seen.fetch_add(1, Ordering::Relaxed) {
            0 => Reply::Events(vec![
                json!({"choices":[{"finish_reason":"tool_calls","delta":{"tool_calls":[{
                    "index":0,"id":"partial-check","type":"function","function":{"name":"exec",
                    "arguments":json!({"operation":"cargo_check","source":"pub fn probe() {}"}).to_string()}
                }]}}]}),
            ]),
            1 => Reply::Pulsed(4),
            2 => {
                let messages = body["messages"].as_array().unwrap();
                assert_eq!(messages[3]["tool_call_id"], "partial-check");
                assert!(messages.last().unwrap()["content"]
                    .as_str()
                    .unwrap()
                    .contains("缩短推理"));
                Reply::Json(RIGHT)
            }
            _ => panic!("unexpected model request"),
        }
    });
    let temp = tempfile::tempdir().unwrap();
    let prompt = format!("{PROMPT}\n```rust-test\n{CHECK}\n```");
    let (result, report) = solve_locally(
        &gateway,
        temp.path(),
        &prompt,
        &[
            "--solve-timeout",
            "100",
            "--candidate-reasoning-timeout",
            "1",
        ],
    );
    assert!(result.status.success(), "{report}");
    assert_eq!(report["requests"], 3);
    assert_eq!(report["tool_executions"], 1);
    assert_eq!(report["calls"][1]["status"], "REASONING_ONLY");
    assert_eq!(report["output_check"], "BEHAVIOR_TESTS_PASS");
}

#[test]
fn complete_exec_source_for_an_inline_signature_is_verified_without_waiting() {
    let gateway = Gateway::start(|body| {
        assert_eq!(body["messages"].as_array().unwrap().len(), 2);
        assert_eq!(body["tools"][0]["function"]["name"], "exec");
        Reply::Events(vec![
            json!({"choices":[{"finish_reason":"tool_calls","delta":{"tool_calls":[{
                "index":0,"id":"checked-inline-api","type":"function","function":{"name":"exec",
                "arguments":json!({"operation":"cargo_check","source":RIGHT}).to_string()}
            }]}}]}),
        ])
    });
    let temp = tempfile::tempdir().unwrap();
    let prompt =
        format!("Implement `pub fn twice(n: i32) -> i32` in lib.rs.\n```rust-test\n{CHECK}\n```");
    let (result, report) =
        solve_locally(&gateway, temp.path(), &prompt, &["--solve-timeout", "30"]);
    assert!(result.status.success(), "{report}");
    assert_eq!(report["requests"], 1);
    assert_eq!(report["used_tool_checkpoint"], true);
    assert_eq!(report["output_check"], "BEHAVIOR_TESTS_PASS");
}

#[test]
fn a_hung_generated_test_is_replaced_blindly_and_the_candidate_is_rechecked() {
    const HUNG: &str =
        "#[test] fn hanging() { loop { std::thread::park(); assert_eq!(task::twice(2), 4); } }";
    for (candidate, expected) in [(RIGHT, true), ("pub fn twice(n: i32) -> i32 { n }", false)] {
        let generated = AtomicUsize::new(0);
        let gateway = Gateway::start(move |body| {
            let messages = body["messages"].as_array().unwrap();
            if messages[0]["content"]
                .as_str()
                .unwrap()
                .contains("独立的 Rust 验证工程师")
            {
                if generated.fetch_add(1, Ordering::Relaxed) == 0 {
                    return Reply::Json(HUNG);
                }
                assert_eq!(messages.len(), 2);
                let instruction = messages[1]["content"].as_str().unwrap();
                assert!(instruction.starts_with(PROMPT));
                assert!(instruction.contains("执行时阻塞"));
                assert!(!instruction.contains(candidate));
                return Reply::Json(CHECK);
            }
            Reply::Json(candidate)
        });
        let temp = tempfile::tempdir().unwrap();
        let (result, report) = solve_locally(
            &gateway,
            temp.path(),
            PROMPT,
            &[
                "--jobs",
                "1",
                "--rounds",
                "3",
                "--solve-timeout",
                "90",
                "--verify-timeout",
                "6",
            ],
        );
        assert_eq!(result.status.success(), expected, "{report}");
        assert_eq!(report["suite_regenerated"], true);
        assert_eq!(report["verification"]["generated_test_failures"], 1);
        assert_eq!(report["requests"], 3);
        assert_eq!(
            report["verification"]["status"],
            if expected {
                "BEHAVIOR_TESTS_PASS"
            } else {
                "VERIFY_TEST_FAIL"
            }
        );
    }
}

#[test]
fn checked_source_with_inherent_api_is_validated_without_another_model_round() {
    const SOURCE: &str = "pub struct Counter(u32); impl Counter { pub fn new() -> Self { Self(0) } } pub fn value(counter: Counter) -> u32 { counter.0 }";
    let prompt = "Implement the API.\n```rust\npub struct Counter(u32);\nimpl Counter { pub fn new() -> Counter; }\npub fn value(counter: Counter) -> u32;\n```\n```rust-test\n#[test] fn public_behavior() { assert_eq!(task::value(task::Counter::new()), 0); }\n```";
    for operation in ["cargo_check", "cargo_test"] {
        let seen = AtomicUsize::new(0);
        let gateway = Gateway::start(move |body| {
            assert_eq!(seen.fetch_add(1, Ordering::Relaxed), 0);
            assert_eq!(body["tools"][0]["function"]["name"], "exec");
            Reply::Events(vec![
                json!({"choices":[{"finish_reason":"tool_calls","delta":{"tool_calls":[{
                    "index":0,"id":"complete-tool-source","type":"function","function":{"name":"exec",
                    "arguments":json!({"operation":operation,"source": SOURCE}).to_string()}
                }]}}]}),
            ])
        });
        let temp = tempfile::tempdir().unwrap();
        let (result, report) =
            solve_locally(&gateway, temp.path(), prompt, &["--solve-timeout", "30"]);
        assert!(result.status.success(), "{report}");
        assert_eq!(report["requests"], 1);
        assert_eq!(report["used_tool_checkpoint"], true);
        assert_eq!(report["output_check"], "BEHAVIOR_TESTS_PASS");
    }
}

#[test]
fn transient_gateway_failure_retries_the_candidate_once() {
    for repeated_failure in [false, true] {
        let seen = AtomicUsize::new(0);
        let gateway = Gateway::start(move |_| {
            if seen.fetch_add(1, Ordering::Relaxed) == 0 || repeated_failure {
                Reply::BadGateway
            } else {
                Reply::Json(RIGHT)
            }
        });
        let temp = tempfile::tempdir().unwrap();
        let prompt = format!("{PROMPT}\n```rust-test\n{CHECK}\n```\n");
        let (result, report) = solve_locally(&gateway, temp.path(), &prompt, &["--no-exec-tool"]);
        assert_eq!(result.status.success(), !repeated_failure, "{report}");
        assert_eq!(report["calls"][0]["detail"], "HTTP 502");
        assert_eq!(report["requests"], 2);
        assert_eq!(report["request_timeouts"], 0);
        assert_eq!(report["transport_retries"]["candidate"], 1);
        let requests = gateway.requests.lock().unwrap();
        assert_eq!(requests[0], requests[1]);
    }
}

#[test]
fn retries_candidate_after_independent_suite_arrives() {
    let candidate_calls = AtomicUsize::new(0);
    let gateway = Gateway::start(move |body| {
        let messages = body["messages"].as_array().unwrap();
        if messages[0]["content"]
            .as_str()
            .unwrap()
            .contains("独立的 Rust 验证工程师")
        {
            return Reply::Delayed(Duration::from_millis(1300), CHECK);
        }
        if candidate_calls.fetch_add(1, Ordering::Relaxed) < 2 {
            Reply::BadGateway
        } else {
            assert!(body.get("tools").is_none());
            Reply::Json(RIGHT)
        }
    });
    let temp = tempfile::tempdir().unwrap();
    let (result, report) = solve_locally(&gateway, temp.path(), PROMPT, &["--solve-timeout", "30"]);
    assert!(result.status.success(), "{report}");
    assert_eq!(report["requests"], 4);
    assert_eq!(report["retry_after_suite"], true);
    assert_eq!(report["transport_retries"]["candidate"], 2);
}

#[test]
fn reserves_delivery_time_and_reuses_only_an_eligible_tool_candidate() {
    for (source, public_tests, expected) in [
        (RIGHT, false, true),
        ("pub fn twice(_: i32) -> i32 { todo!() }", false, false),
        ("pub fn probe(n: i32) -> i32 { n }", false, false),
        (RIGHT, true, false),
    ] {
        let gateway = Gateway::start(move |body| {
            let messages = body["messages"].as_array().unwrap();
            if messages[0]["content"]
                .as_str()
                .unwrap()
                .contains("独立的 Rust 验证工程师")
            {
                return Reply::Json("#[test] fn empty() {}");
            }
            assert_eq!(messages.len(), 2, "started a late model follow-up");
            Reply::Events(vec![
                json!({"choices":[{"finish_reason":"tool_calls","delta":{"tool_calls":[{
                    "index":0,"id":"checkpoint","type":"function","function":{"name":"exec",
                        "arguments":json!({"operation":"cargo_check","source":source}).to_string()}
                }]}}]}),
            ])
        });
        let temp = tempfile::tempdir().unwrap();
        let mut prompt = format!("{PROMPT}\n```rust\npub fn twice(n: i32) -> i32;\n```\n");
        if public_tests {
            prompt.push_str(&format!("\n```rust-test\n{CHECK}\n```\n"));
        }
        let (result, report) = solve_locally(
            &gateway,
            temp.path(),
            &prompt,
            &["--jobs", "1", "--solve-timeout", "4"],
        );
        assert_eq!(result.status.success(), expected, "{report}");
        assert_eq!(report["used_tool_checkpoint"], expected, "{report}");
        assert_eq!(
            report["requests"],
            if public_tests { 1 } else { 3 },
            "{report}"
        );
        if expected {
            assert_eq!(report["output_check"], "CHECK_OK");
            assert_eq!(report["verification"]["mode"], "compile_only");
        } else {
            assert_eq!(report["status"], "FOLLOWUP_BUDGET");
        }
    }
}

#[test]
fn a_compile_repair_starts_before_the_independent_test_returns() {
    let repair_started = Arc::new((Mutex::new(false), Condvar::new()));
    let flag = repair_started.clone();
    let gateway = Gateway::start(move |body| {
        let messages = body["messages"].as_array().unwrap();
        let system = messages[0]["content"].as_str().unwrap();
        let (ready, signal) = flag.as_ref();
        if system.contains("独立的 Rust 验证工程师") {
            let (ready, _) = signal
                .wait_timeout_while(ready.lock().unwrap(), Duration::from_secs(4), |ready| {
                    !*ready
                })
                .unwrap();
            assert!(*ready, "candidate repair waited for the test generator");
            Reply::Json(CHECK)
        } else if messages.len() > 2 {
            assert!(messages.last().unwrap()["content"]
                .as_str()
                .unwrap()
                .contains("missing"));
            *ready.lock().unwrap() = true;
            signal.notify_all();
            Reply::Json("```rust-edit\n[{\"old\":\"missing(n)\",\"new\":\"n * 2\"}]\n```")
        } else {
            Reply::Json("pub fn twice(n: i32) -> i32 { missing(n) }")
        }
    });
    let temp = tempfile::tempdir().unwrap();
    let (result, report) = solve_locally(
        &gateway,
        temp.path(),
        PROMPT,
        &["--jobs", "2", "--rounds", "3"],
    );
    assert!(result.status.success(), "{report}");
    assert_eq!(report["early_compile_repair"], true);
    assert_eq!(report["requests"], 3);
}

#[test]
fn passing_compilation_does_not_publish_a_wrong_candidate_in_verified_mode() {
    let gateway = Gateway::start(|_| Reply::Json("pub fn twice(n: i32) -> i32 { n }"));
    let temp = tempfile::tempdir().unwrap();
    let prompt = format!("{PROMPT}\n```rust-test\n{CHECK}\n```\n");
    let (result, report) = solve_locally(&gateway, temp.path(), &prompt, &["--rounds", "1"]);
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(report["status"], "VERIFY_TEST_FAIL");
    assert!(!temp.path().join("测 试结果/src/lib.rs").exists());
}

fn slow_test_gateway(candidate: &'static str) -> Gateway {
    let tests = AtomicUsize::new(0);
    Gateway::start(move |body| {
        let messages = body["messages"].as_array().unwrap();
        if messages[0]["content"]
            .as_str()
            .unwrap()
            .contains("独立的 Rust 验证工程师")
        {
            assert_eq!(messages.len(), 2);
            assert_eq!(messages[1]["content"], PROMPT);
            if tests.fetch_add(1, Ordering::Relaxed) == 0 {
                return Reply::Delayed(Duration::from_millis(3500), CHECK);
            }
            Reply::Json(CHECK)
        } else {
            Reply::Json(candidate)
        }
    })
}

#[test]
fn standby_test_request_shortens_a_slow_case_under_the_same_deadline() {
    let measured = |delay: &str| {
        let gateway = slow_test_gateway(RIGHT);
        let temp = tempfile::tempdir().unwrap();
        let (result, report) = solve_locally(
            &gateway,
            temp.path(),
            PROMPT,
            &["--solve-timeout", "30", "--test-hedge-after", delay],
        );
        assert!(result.status.success(), "{report}");
        report
    };
    let baseline = measured("0");
    let hedged = measured("1");
    eprintln!(
        "controlled slowdown: without backup {:.2}s, with backup {:.2}s",
        baseline["solve_seconds"].as_f64().unwrap(),
        hedged["solve_seconds"].as_f64().unwrap()
    );
    assert!(
        hedged["solve_seconds"].as_f64().unwrap() + 0.8
            < baseline["solve_seconds"].as_f64().unwrap()
    );
    assert_eq!(baseline["requests"], 2);
    assert_eq!(hedged["requests"], 3);
    assert_eq!(hedged["test_hedge"], "HEDGE_BACKUP");
    assert_eq!(hedged["calls"][0]["status"], "HEDGE_CANCELED");
    assert_eq!(hedged["request_timeouts"], 0);
    assert_eq!(hedged["verification"]["counts"]["passed"], 1);
}

#[test]
fn backup_tests_still_reject_a_candidate_that_only_compiles() {
    let gateway = slow_test_gateway("pub fn twice(n: i32) -> i32 { n }");
    let temp = tempfile::tempdir().unwrap();
    let (result, report) = solve_locally(
        &gateway,
        temp.path(),
        PROMPT,
        &["--solve-timeout", "30", "--test-hedge-after", "1"],
    );
    assert_eq!(report["test_hedge"], "HEDGE_BACKUP");
    assert_eq!(report["verification"]["status"], "VERIFY_TEST_FAIL");
    assert_eq!(result.status.code(), Some(1));
    assert!(!temp.path().join("测 试结果/src/lib.rs").exists());
}

#[test]
fn repeated_failed_code_gets_explicit_feedback_without_recompilation() {
    let gateway = Gateway::start(|body| {
        let last = body["messages"].as_array().unwrap().last().unwrap()["content"]
            .as_str()
            .unwrap();
        if last.contains("与已失败的版本相同") {
            Reply::Json(RIGHT)
        } else {
            Reply::Json("pub fn twice(n: i32) -> i32 { n }")
        }
    });
    let temp = tempfile::tempdir().unwrap();
    let prompt = format!("{PROMPT}\n```rust-test\n{CHECK}\n```\n");
    let (result, report) = solve_locally(&gateway, temp.path(), &prompt, &["--rounds", "3"]);
    assert!(result.status.success(), "{report}");
    assert_eq!(report["reused_failures"], 1);
    assert_eq!(
        report["rounds"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|round| round["check"] == "CHECK_OK")
            .count(),
        2
    );
}

#[test]
fn empty_generated_tests_do_not_win_or_mark_a_candidate_verified() {
    let gateway = Gateway::start(|body| {
        let system = body["messages"][0]["content"].as_str().unwrap();
        if system.contains("本轮只写一个") {
            Reply::Json(CHECK)
        } else if system.contains("独立的 Rust 验证工程师") {
            Reply::Json("#[test] fn empty() {} // assert_eq!(1, 2);")
        } else {
            Reply::Json(RIGHT)
        }
    });
    let temp = tempfile::tempdir().unwrap();
    let (result, report) = solve_locally(&gateway, temp.path(), PROMPT, &["--solve-timeout", "30"]);
    assert!(result.status.success(), "{report}");
    assert_eq!(report["requests"], 3);
    assert_eq!(
        report["attempt_restarts"]["verification"],
        "VERIFY_NO_SUITE"
    );
}

#[test]
fn solve_deadline_is_distinct_from_course_request_timeout() {
    let gateway = Gateway::start(|_| Reply::Slow);
    let temp = tempfile::tempdir().unwrap();
    let (result, report) = solve_locally(
        &gateway,
        temp.path(),
        PROMPT,
        &["--variant", "skill", "--solve-timeout", "1"],
    );
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(report["status"], "SOLVE_TIMEOUT");
    assert_eq!(report["requests"], 1);
    assert_eq!(report["request_timeouts"], 0);
}

#[test]
fn evaluator_runs_original_baseline_and_judge_after_delivery() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../final/rbench");
    if !source.join("Cargo.toml").is_file() {
        eprintln!("The standalone Harness checkout has no course tools for this integration test.");
        return;
    }
    let gateway = Gateway::start(|body| {
        if body["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("独立的 Rust 验证工程师")
        {
            Reply::Json(CHECK)
        } else {
            Reply::Json(RIGHT)
        }
    });
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path().join("course");
    let task = repo.join("gotcha/tasks/03-000-example");
    fs::create_dir_all(task.join("src")).unwrap();
    fs::create_dir_all(task.join("tests")).unwrap();
    fs::create_dir_all(repo.join("final/rbench")).unwrap();
    fs::write(task.join("prompt.md"), PROMPT).unwrap();
    fs::write(
        task.join("Cargo.toml"),
        "[package]\nname = \"task\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    fs::write(
        task.join("src/lib.rs"),
        "compile_error!(\"reference must not be used\");",
    )
    .unwrap();
    fs::write(
        task.join("tests/hidden.rs"),
        "#[test] fn hidden_marker() { assert_eq!(task::twice(5), 10); }",
    )
    .unwrap();
    for file in [
        "Cargo.toml",
        "Cargo.lock",
        "src/lib.rs",
        "src/bin/judge.rs",
        "src/bin/baseline.rs",
    ] {
        let target = repo.join("final/rbench").join(file);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(source.join(file), target).unwrap();
    }
    let out = temp.path().join("official");
    let mut command = Command::new(env!("CARGO_BIN_EXE_evaluate"));
    gateway.configure(&mut command);
    let output = command
        .arg(&out)
        .arg("--repo")
        .arg(&repo)
        .args([
            "--task",
            "03-000",
            "--variants",
            "v0",
            "verified",
            "--no-rustdoc",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value =
        serde_json::from_slice(&fs::read(out.join("summary.json")).unwrap()).unwrap();
    assert_eq!(report["rows"][0]["baseline_verdict"], "PASS", "{report}");
    assert_eq!(report["rows"][1]["judge_verdict"], "PASS", "{report}");
    assert_eq!(report["rows"][0]["requests"], 1);
    assert_eq!(report["rows"][1]["requests"], 2);
    let requests = gateway.requests.lock().unwrap();
    assert!(!requests
        .iter()
        .any(|request| request.to_string().contains("hidden_marker")));
}
