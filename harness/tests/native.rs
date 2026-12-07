use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::Path,
    process::{Command, Output},
    sync::{
        atomic::{AtomicBool, Ordering},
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
            .env("MIMO_HTTP_TIMEOUT_SECS", "5")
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
    let (kind, body) = match respond(&request) {
        Reply::Json(code) => (
            "application/json",
            json!({
                "choices":[{"message":{"content":code},"finish_reason":"stop"}],
                "usage":{"prompt_tokens":7,"completion_tokens":5,"total_tokens":12}
            })
            .to_string(),
        ),
        Reply::Sse(code) => {
            let one = json!({"choices":[{"delta":{"reasoning_content":"ignored","content":code}}]});
            let two = json!({"choices":[{"delta":{},"finish_reason":"stop"}],
                "usage":{"prompt_tokens":9,"completion_tokens":6,"total_tokens":15,"completion_tokens_details":{"reasoning_tokens":2}}});
            (
                "text/event-stream",
                format!("data: {one}\r\n\r\ndata: {two}\r\n\r\ndata: [DONE]\r\n\r\n"),
            )
        }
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
