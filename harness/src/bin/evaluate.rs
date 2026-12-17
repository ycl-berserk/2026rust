use std::{
    collections::BTreeMap,
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

use clap::{Parser, ValueEnum};
use rust_harness::{
    metrics,
    model::{message, Call, Model, MODEL},
    process, repository_root, solve, validate_output, Options, Variant, BASE_SYSTEM,
};
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, ValueEnum)]
enum Mode {
    V0,
    Skill,
    Fast,
    Full,
    Verified,
}

impl Mode {
    fn name(self) -> &'static str {
        match self {
            Self::V0 => "v0",
            Self::Skill => "skill",
            Self::Fast => "fast",
            Self::Full => "full",
            Self::Verified => "verified",
        }
    }

    fn variant(self) -> Option<Variant> {
        Some(match self {
            Self::V0 => return None,
            Self::Skill => Variant::Skill,
            Self::Fast => Variant::Fast,
            Self::Full => Variant::Full,
            Self::Verified => Variant::Verified,
        })
    }
}

#[derive(Parser)]
#[command(about = "Evaluate Rust Harness modes against the original course judge")]
struct Args {
    output: PathBuf,
    #[arg(long)]
    repo: Option<PathBuf>,
    #[arg(long)]
    task: Vec<String>,
    #[arg(long, value_enum, num_args = 1.., default_values = ["v0", "verified"])]
    variants: Vec<Mode>,
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u64).range(1..))]
    runs: u64,
    #[arg(long, default_value_t = 180, value_parser = clap::value_parser!(u64).range(1..))]
    judge_timeout: u64,
    #[command(flatten)]
    options: Options,
}

#[tokio::main(worker_threads = 2)]
async fn main() -> ExitCode {
    match evaluate(Args::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Evaluation could not continue: {error}");
            ExitCode::from(2)
        }
    }
}

async fn evaluate(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    validate_output(&args.output)?;
    let repo = args.repo.unwrap_or_else(repository_root).canonicalize()?;
    let tasks_dir = repo.join("gotcha/tasks").canonicalize()?;
    let output = std::path::absolute(args.output)?;
    if output.starts_with(&tasks_dir) {
        return Err("Choose an output directory outside official tasks".into());
    }
    let mut tasks = Vec::new();
    for entry in fs::read_dir(&tasks_dir)? {
        let path = entry?.path();
        if !path.join("prompt.md").is_file() {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy();
        if args.task.is_empty() || args.task.iter().any(|filter| matches_task(&name, filter)) {
            tasks.push(path);
        }
    }
    tasks.sort_unstable();
    if tasks.is_empty()
        || args.task.iter().any(|filter| {
            tasks
                .iter()
                .filter(|path| matches_task(&path.file_name().unwrap().to_string_lossy(), filter))
                .count()
                != 1
        })
    {
        return Err("--task must name an official task by full name or ID".into());
    }
    let mut modes = args.variants.clone();
    modes.sort_unstable();
    modes.dedup();
    if modes.len() != args.variants.len() {
        return Err("Choose distinct variants".into());
    }
    let model = Model::from_env()?;
    let binaries = build_course_tools(&repo)?;
    fs::create_dir_all(&output)?;
    let config = json!({"model_config":model.config(),"tasks":tasks.iter().map(|p|p.file_name().unwrap().to_string_lossy()).collect::<Vec<_>>(),
        "runs":args.runs,"variants":args.variants.iter().map(|mode|mode.name()).collect::<Vec<_>>(),
        "solve_timeout":args.options.solve_timeout,"judge_timeout":args.judge_timeout,
        "jobs":args.options.jobs,"rounds":args.options.rounds});
    let mut rows = Vec::new();
    save_report(&output, &config, &rows)?;
    for task in tasks {
        let name = task.file_name().unwrap().to_string_lossy().into_owned();
        let prompt = fs::read_to_string(task.join("prompt.md"))?;
        for trial in 1..=args.runs {
            for mode in &args.variants {
                let started = Instant::now();
                let run_dir = output
                    .join(&name)
                    .join(format!("run-{trial}"))
                    .join(mode.name());
                let result = if let Some(variant) = mode.variant() {
                    let mut options = args.options.clone();
                    options.variant = variant;
                    run_solver(
                        &model,
                        &prompt,
                        &task,
                        &run_dir,
                        &binaries["judge"],
                        args.judge_timeout,
                        &options,
                    )
                    .await
                } else {
                    let (model, task, run_dir, baseline) = (
                        model.clone(),
                        task.clone(),
                        run_dir.clone(),
                        binaries["baseline"].clone(),
                    );
                    let handle = tokio::runtime::Handle::current();
                    tokio::task::spawn_blocking(move || {
                        run_baseline(
                            &model,
                            &task,
                            &run_dir,
                            &baseline,
                            args.judge_timeout,
                            &handle,
                        )
                    })
                    .await
                    .map_err(|error| error.to_string())
                    .and_then(|result| result)
                };
                let mut row =
                    result.unwrap_or_else(|error| json!({"verdict":"JUDGE_ERROR","detail":error}));
                row["task"] = json!(name);
                row["variant"] = json!(mode.name());
                row["trial"] = json!(trial);
                row["concept"] = json!(concept(&name));
                row["wall_seconds"] = json!(started.elapsed().as_secs_f64());
                println!(
                    "{name} {trial} {} {}",
                    mode.name(),
                    row["verdict"].as_str().unwrap_or("JUDGE_ERROR")
                );
                rows.push(row);
                save_report(&output, &config, &rows)?;
            }
        }
    }
    Ok(())
}

fn matches_task(name: &str, filter: &str) -> bool {
    name == filter
        || (filter.len() == 6
            && name
                .strip_prefix(filter)
                .is_some_and(|rest| rest.starts_with('-')))
}

fn concept(name: &str) -> &'static str {
    match name.get(..6).unwrap_or("") {
        "03-170" | "03-268" | "03-269" | "03-306" => "TryLockError",
        "03-279" | "03-304" => "锁中毒恢复与降级",
        "03-330" => "锁中毒恢复与降级 / Pipe",
        "03-332" => "锁中毒恢复与降级 / Wake",
        "03-335" => "TryLockError / Windows 共享模式",
        "03-337" => "TryLockError / Interval 校验",
        "03-338" => "TryLockError / Countdown 迭代器",
        "03-346" => "TryLockError / Countdown 迭代器",
        "03-008" => "运算符 trait",
        "03-254" => "Box 分配复用",
        "03-255" => "迭代器",
        "03-283" => "零分配格式化",
        _ => "未分类",
    }
}

fn build_course_tools(
    repo: &Path,
) -> Result<BTreeMap<String, PathBuf>, Box<dyn std::error::Error>> {
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/rbench");
    let result = process::run(
        process::tool("CARGO")
            .args([
                "build",
                "--locked",
                "--release",
                "--message-format=json",
                "--bin",
                "judge",
                "--bin",
                "baseline",
                "--target-dir",
            ])
            .arg(&target)
            .current_dir(repo.join("final/rbench")),
        Duration::from_secs(600),
        2_000_000,
    )?;
    if !result.status.is_some_and(|status| status.success()) {
        return Err(result.log.into());
    }
    let target = target.canonicalize()?;
    let tools: BTreeMap<_, _> = result
        .log
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|value| {
            let name = value["target"]["name"].as_str()?;
            if value["reason"] != "compiler-artifact" || !matches!(name, "judge" | "baseline") {
                return None;
            }
            let path = PathBuf::from(value["executable"].as_str()?)
                .canonicalize()
                .ok()?;
            (path.is_file() && path.starts_with(&target)).then(|| (name.to_owned(), path))
        })
        .collect();
    if tools.len() != 2 {
        return Err("Cargo did not report both course tools".into());
    }
    Ok(tools)
}

async fn run_solver(
    model: &Model,
    prompt: &str,
    task: &Path,
    out: &Path,
    judge: &Path,
    judge_timeout: u64,
    options: &Options,
) -> Result<Value, String> {
    let mut solution = solve(prompt, model, options).await?;
    solution.save(out).map_err(|error| error.to_string())?;
    let report = &mut solution.report;
    let mut judge_verdict = None;
    if solution.code.is_some() {
        let mut command = Command::new(judge);
        process::sanitize(&mut command);
        let judged = process::run(
            command
                .arg(task)
                .arg(out.join("src/lib.rs"))
                .current_dir(out)
                .env("RBENCH_TEST_TIMEOUT_SECS", judge_timeout.to_string()),
            Duration::from_secs(judge_timeout.saturating_add(15)),
            32_000,
        )
        .map_err(|e| e.to_string())?;
        fs::write(out.join("judge.log"), &judged.log).map_err(|e| e.to_string())?;
        judge_verdict = if judged.status.is_none() {
            Some("TIMEOUT".to_owned())
        } else {
            judged
                .log
                .lines()
                .find_map(|line| line.strip_prefix("VERDICT: "))
                .map(str::to_owned)
        };
    }
    let request_timeout = report["request_timeouts"].as_u64().unwrap_or(0) > 0;
    let status = report["status"].as_str().unwrap_or("UNVERIFIED");
    let verdict = if request_timeout {
        "TIMEOUT"
    } else if let Some(judge) = &judge_verdict {
        judge.as_str()
    } else if solution.code.is_some() {
        "JUDGE_ERROR"
    } else if options.variant == Variant::Verified && status.starts_with("VERIFY") {
        "UNVERIFIED"
    } else {
        status
    };
    let verdict = verdict.to_owned();
    report["verdict"] = json!(verdict);
    report["judge_verdict"] = json!(judge_verdict);
    report["timeout_stage"] = json!(if request_timeout {
        Some("request")
    } else if report["judge_verdict"] == "TIMEOUT" {
        Some("judge")
    } else {
        None
    });
    Ok(report.clone())
}

fn copy_task(from: &Path, to: &Path, relative: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if matches!(name.to_str(), Some("ai" | "target" | ".git")) {
            continue;
        }
        let path = relative.join(&name);
        if path == Path::new("src/lib.rs") {
            continue;
        }
        if entry.file_type()?.is_dir() {
            copy_task(&entry.path(), &to.join(&name), &path)?;
        } else if entry.file_type()?.is_file() {
            fs::copy(entry.path(), to.join(name))?;
        }
    }
    Ok(())
}

fn run_baseline(
    model: &Model,
    task: &Path,
    out: &Path,
    baseline: &Path,
    judge_timeout: u64,
    handle: &tokio::runtime::Handle,
) -> Result<Value, String> {
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let copy = temp.path().join(task.file_name().unwrap());
    copy_task(task, &copy, Path::new("")).map_err(|e| e.to_string())?;
    fs::create_dir_all(copy.join("src")).map_err(|e| e.to_string())?;
    fs::write(copy.join("src/lib.rs"), "").map_err(|e| e.to_string())?;
    let prompt = fs::read_to_string(copy.join("prompt.md")).map_err(|e| e.to_string())?;
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| e.to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let gateway = format!(
        "http://{}/v1",
        listener.local_addr().map_err(|e| e.to_string())?
    );
    let stop = Arc::new(AtomicBool::new(false));
    let quit = stop.clone();
    let model_worker = model.clone();
    let handle = handle.clone();
    let server =
        thread::spawn(move || baseline_relay(listener, &model_worker, &prompt, &quit, &handle));
    let mut command = Command::new(baseline);
    process::sanitize(&mut command);
    command
        .arg(&copy)
        .args(["--runs", "1"])
        .current_dir(&copy)
        .env("MIMO_BASE_URL", gateway)
        .env("MIMO_API_KEY", "local-meter")
        .env("MIMO_MODEL", MODEL)
        .env(
            "MIMO_MAX_TOKENS",
            model
                .max_tokens()
                .map_or_else(|| "none".to_owned(), |limit| limit.to_string()),
        )
        .env(
            "MIMO_HTTP_TIMEOUT_SECS",
            (model.timeout_seconds() + 5).to_string(),
        )
        .env("RBENCH_TEST_TIMEOUT_SECS", judge_timeout.to_string());
    let result = process::run(
        &mut command,
        Duration::from_secs(
            model
                .timeout_seconds()
                .saturating_add(judge_timeout)
                .saturating_add(20),
        ),
        32_000,
    );
    stop.store(true, Ordering::Release);
    let calls = server.join().map_err(|_| "Baseline relay failed")?;
    let result = result.map_err(|e| e.to_string())?;
    fs::write(out.join("baseline.log"), result.log).map_err(|e| e.to_string())?;
    let baseline_result = fs::read_to_string(copy.join("ai/result.txt")).unwrap_or_default();
    fs::write(out.join("baseline-result.txt"), &baseline_result).map_err(|e| e.to_string())?;
    let baseline_verdict = baseline_result
        .lines()
        .find_map(|line| line.strip_prefix("run 1: "))
        .unwrap_or("JUDGE_ERROR");
    if copy.join("ai/attempt.rs").is_file() {
        fs::create_dir_all(out.join("src")).map_err(|e| e.to_string())?;
        fs::copy(copy.join("ai/attempt.rs"), out.join("src/lib.rs")).map_err(|e| e.to_string())?;
    }
    let verdict = calls
        .last()
        .filter(|call| call.status != "OK")
        .map_or(baseline_verdict, |c| c.status.as_str());
    let mut report = metrics(&calls);
    report["verdict"] = json!(verdict);
    report["baseline_verdict"] = json!(baseline_verdict);
    report["timeout_stage"] = json!(if verdict == "TIMEOUT" {
        Some(if report["request_timeouts"] != 0 {
            "request"
        } else {
            "judge"
        })
    } else {
        None
    });
    Ok(report)
}

fn baseline_relay(
    listener: TcpListener,
    model: &Model,
    prompt: &str,
    stop: &AtomicBool,
    runtime: &tokio::runtime::Handle,
) -> Vec<Call> {
    let mut calls = Vec::new();
    while !stop.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((mut socket, _)) => {
                let response = read_request(&socket).and_then(|request| {
                    let messages = [message("system", BASE_SYSTEM), message("user", prompt)];
                    if !calls.is_empty()
                        || request["model"] != MODEL
                        || request["temperature"].as_f64() != Some(1.0)
                        || request["thinking"] != json!({"type":"enabled"})
                        || request["messages"] != json!(messages)
                        || request.get("max_tokens")
                            != model.max_tokens().as_ref().map(|v| json!(v)).as_ref()
                    {
                        return Err(io::Error::other("Invalid baseline request"));
                    }
                    let (content, call) = runtime.block_on(model.ask(&messages, None, None));
                    let succeeded = call.status == "OK";
                    calls.push(call);
                    if !succeeded {
                        return Err(io::Error::other("Upstream request failed"));
                    }
                    Ok(json!({"choices":[{"message":{"content":content.text()}}]}))
                });
                let (status, body) = response.map_or_else(
                    |_| {
                        (
                            "400 Bad Request",
                            json!({"error":"baseline request failed"}),
                        )
                    },
                    |value| ("200 OK", value),
                );
                let body = body.to_string();
                let _ = socket.set_write_timeout(Some(Duration::from_secs(3)));
                let _ = write!(socket, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(15))
            }
            Err(_) => break,
        }
    }
    calls
}

fn read_request(socket: &TcpStream) -> io::Result<Value> {
    socket.set_nonblocking(false)?;
    socket.set_read_timeout(Some(Duration::from_secs(3)))?;
    let mut reader = BufReader::new(socket);
    let mut line = String::new();
    (&mut reader).take(8_192).read_line(&mut line)?;
    if !line.starts_with("POST /v1/chat/completions HTTP/") {
        return Err(io::Error::other("Unexpected path"));
    }
    let mut length = None;
    for _ in 0..32 {
        line.clear();
        (&mut reader).take(8_192).read_line(&mut line)?;
        if line.trim().is_empty() {
            break;
        }
        if let Some((header, value)) = line.split_once(':') {
            if header.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse::<usize>().ok();
            }
        }
    }
    let length = length
        .filter(|length| (1..=2_000_000).contains(length))
        .ok_or_else(|| io::Error::other("Invalid request length"))?;
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    Ok(serde_json::from_slice(&body)?)
}

fn save_report(output: &Path, config: &Value, rows: &[Value]) -> io::Result<()> {
    let mut groups = BTreeMap::<String, (usize, usize, usize)>::new();
    for row in rows {
        let variant = row["variant"].as_str().unwrap_or("");
        let verdict = row["verdict"].as_str().unwrap_or("");
        for group in [
            variant.to_owned(),
            format!("{variant} / {}", row["concept"].as_str().unwrap_or("")),
        ] {
            let stats = groups.entry(group).or_default();
            stats.0 += 1;
            stats.1 += usize::from(verdict == "PASS");
            stats.2 += usize::from(verdict == "TIMEOUT" || verdict == "SOLVE_TIMEOUT");
        }
    }
    let summary: BTreeMap<_, _> = groups.into_iter().map(|(name, (runs, passed, timeouts))| {
        (name, json!({"runs":runs,"passed":passed,"timeouts":timeouts,"pass_rate":passed as f64 / runs as f64}))
    }).collect();
    let mut tmp = tempfile::NamedTempFile::new_in(output)?;
    serde_json::to_writer_pretty(
        tmp.as_file_mut(),
        &json!({"config":config,"rows":rows,"summary":summary}),
    )?;
    tmp.persist(output.join("summary.json"))?;
    Ok(())
}
