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
fn generated_test_replacement_is_blind_and_candidates_are_revalidated() {
    let gateway = Gateway::start(|body| {
        let messages = body["messages"].as_array().unwrap();
        let system = messages[0]["content"].as_str().unwrap();
        if messages.len() > 2 {
            assert!(messages.last().unwrap()["content"]
                .as_str()
                .unwrap()
                .contains("REGENERATE_SUITE"));
            Reply::Json("REGENERATE_SUITE")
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
    assert_eq!(report["round_limit"], 6);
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
