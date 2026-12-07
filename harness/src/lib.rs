mod check;
pub mod model;
pub mod process;
mod rustdocs;
mod verification;

use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        LazyLock,
    },
    time::{Duration, Instant},
};

use clap::{Args, ValueEnum};
use regex::Regex;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use check::{Attempt, Checked};
use model::{message, Call, Message, Model};
use verification::{fenced, Suite, SuiteReply};

pub const BASE_SYSTEM: &str = "你是 Rust 程序员，只输出 lib.rs";
const SOLVER_SYSTEM: &str =
    "你是 Rust 程序员，默认只输出 lib.rs。收到修复请求时按要求的格式返回修改。";
const SKILL: &str = include_str!("rust_skill.txt");
const CODE_LIMIT: u64 = 115;
const TEST_LIMIT: u64 = 95;
const TEST_RETRY: u64 = 75;
const REVIEW_LIMIT: u64 = 65;
const EDIT_FORMAT: &str = concat!(
    "小幅修改可返回 rust-edit 代码块，内容是 JSON 数组，每项含 old 和 new 字符串。",
    "old 必须唯一且逐字匹配当前源码，各项互不重叠。较大改动返回完整 lib.rs。"
);

static CODE_FENCE: LazyLock<Regex> = LazyLock::new(|| fenced("(?i:rust|rs)?"));
static SOURCE_EDIT: LazyLock<Regex> = LazyLock::new(|| fenced("rust-edit"));
static EXPECTATION_EDIT: LazyLock<Regex> = LazyLock::new(|| fenced("rust-test-edit"));
static SUITE_EDIT: LazyLock<Regex> = LazyLock::new(|| fenced("rust-test"));

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Variant {
    Verified,
    Full,
    Fast,
    Skill,
}

#[derive(Args, Clone)]
pub struct Options {
    #[arg(long, value_enum, default_value = "verified")]
    pub variant: Variant,
    #[arg(long, default_value_t = 4, value_parser = clap::value_parser!(u64).range(1..))]
    pub rounds: u64,
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u64).range(1..=2))]
    pub jobs: u64,
    #[arg(long, default_value_t = 45, value_parser = clap::value_parser!(u64).range(1..))]
    pub check_timeout: u64,
    #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u64).range(1..))]
    pub verify_timeout: u64,
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..))]
    pub solve_timeout: Option<u64>,
    #[arg(long)]
    pub no_rustdoc: bool,
    #[arg(long)]
    pub runtime_rustdoc: bool,
}

impl Options {
    fn bounded(&self) -> bool {
        self.variant == Variant::Verified && self.solve_timeout.is_some()
    }
}

pub struct Solution {
    pub code: Option<String>,
    pub report: Value,
    attempts: Vec<Attempt>,
    suite: Option<Suite>,
}

impl Solution {
    pub fn save(&mut self, output: &Path) -> io::Result<()> {
        ensure_empty(output)?;
        fs::create_dir_all(output)?;
        if let Some(suite) = &self.suite {
            fs::write(output.join("verification.rs"), &suite.code)?;
            self.report["verification"]["suite_file"] = json!("verification.rs");
        }
        let mut rounds = Vec::new();
        for (index, attempt) in self.attempts.iter().enumerate() {
            let round = index + 1;
            let diagnostic = format!("check-{round}.txt");
            let candidate = format!("attempt-{round}.rs");
            fs::write(output.join(&diagnostic), &attempt.diagnostic)?;
            fs::write(output.join(&candidate), &attempt.code)?;
            rounds.push(
                json!({"round":round,"check":attempt.check,"source":attempt.source,
                "diagnostic":diagnostic,"attempt":candidate}),
            );
        }
        self.report["rounds"] = json!(rounds);
        fs::write(
            output.join("run.json"),
            serde_json::to_vec_pretty(&self.report)?,
        )?;
        if let Some(code) = &self.code {
            fs::create_dir(output.join("src"))?;
            fs::write(output.join("src/lib.rs"), code)?;
        }
        Ok(())
    }
}

pub fn ensure_empty(output: &Path) -> io::Result<()> {
    if output.exists() && (!output.is_dir() || fs::read_dir(output)?.next().is_some()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Output directory must be empty",
        ));
    }
    Ok(())
}

pub fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}

pub fn validate_output(output: &Path) -> io::Result<()> {
    fn resolve(path: &Path) -> io::Result<PathBuf> {
        if path.exists() {
            return path.canonicalize();
        }
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("Cannot resolve output path"))?;
        let mut result = resolve(parent)?;
        if path.ends_with("..") {
            result.pop();
        } else if let Some(name) = path.file_name() {
            result.push(name);
        }
        Ok(result)
    }
    let output = resolve(&std::path::absolute(output)?)?;
    if repository_root()
        .join("gotcha/tasks")
        .canonicalize()
        .is_ok_and(|tasks| output.starts_with(tasks))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Output directory must be outside official tasks",
        ));
    }
    ensure_empty(&output)
}

pub fn extract_code(reply: &str) -> String {
    let reply = reply.trim().replace("\r\n", "\n");
    let block = CODE_FENCE
        .captures_iter(&reply)
        .filter_map(|capture| capture.get(1))
        .max_by_key(|value| value.as_str().len());
    let code = if let Some(block) = block {
        block.as_str().trim()
    } else if reply.starts_with("```") {
        ""
    } else {
        reply.as_str()
    };
    if code.is_empty() {
        String::new()
    } else {
        format!("{code}\n")
    }
}

fn whole_fence(regex: &Regex, reply: &str) -> Option<String> {
    let cap = regex.captures(reply)?;
    (cap.get(0)?.range() == (0..reply.len())).then(|| cap[1].to_owned())
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SourceEdit {
    old: String,
    new: String,
}

fn apply_source_edits(source: &str, payload: &str) -> Option<String> {
    let edits: Vec<SourceEdit> = serde_json::from_str(payload).ok()?;
    if edits.is_empty() {
        return None;
    }
    let mut replacements = Vec::new();
    for SourceEdit { old, new } in edits {
        let offset = source.find(&old)?;
        if old.is_empty()
            || source[offset..]
                .char_indices()
                .skip(1)
                .any(|(index, _)| source[offset + index..].starts_with(&old))
        {
            return None;
        }
        replacements.push((offset, offset + old.len(), new));
    }
    replacements.sort_unstable_by_key(|(start, ..)| *start);
    let mut result = String::new();
    let mut cursor = 0;
    for (start, end, value) in replacements {
        if start < cursor {
            return None;
        }
        result.push_str(&source[cursor..start]);
        result.push_str(&value);
        cursor = end;
    }
    result.push_str(&source[cursor..]);
    (!result.trim().is_empty()).then(|| format!("{}\n", result.trim_end()))
}

struct Draft {
    code: Option<String>,
    status: String,
    transport: bool,
}

fn parse_candidate(reply: &str, call: &Call, prior: Option<&str>) -> Draft {
    if call.status != "OK" {
        return Draft {
            code: None,
            status: call.status.clone(),
            transport: call.retryable(),
        };
    }
    let text = reply.trim().replace("\r\n", "\n");
    if let Some(edit) = whole_fence(&SOURCE_EDIT, &text) {
        let code = prior.and_then(|prior| apply_source_edits(prior, &edit));
        return Draft {
            status: if code.is_some() { "OK" } else { "INVALID_EDIT" }.into(),
            code,
            transport: false,
        };
    }
    let code = extract_code(&text);
    Draft {
        status: if code.is_empty() { "NO_ANSWER" } else { "OK" }.into(),
        code: (!code.is_empty()).then_some(code),
        transport: false,
    }
}

fn prior(messages: &[Message]) -> Option<&str> {
    messages
        .iter()
        .rev()
        .find(|msg| msg.role == "assistant")
        .map(|msg| msg.content.as_str())
}

async fn draft(
    model: &Model,
    messages: &[Message],
    deadline: Option<Instant>,
    timeout: Option<u64>,
    calls: &mut Vec<Call>,
) -> Draft {
    let (reply, call) = model.ask(messages, deadline, timeout).await;
    let result = parse_candidate(&reply, &call, prior(messages));
    calls.push(call);
    result
}

fn repair(
    initial: &[Message],
    code: &str,
    status: &str,
    diagnostic: &str,
    audit: bool,
) -> Vec<Message> {
    let guidance = if status.starts_with("VERIFY") {
        "独立行为测试未通过。按原题复核诊断，保持公开接口，避免硬编码用例。"
    } else {
        "以下是 Rust 编译器或本地工具诊断。按原题修复并保留公开接口。"
    };
    let output = if audit { "" } else { EDIT_FORMAT };
    let mut messages = initial.to_vec();
    messages.push(message("assistant", code));
    messages.push(message(
        "user",
        format!("{guidance}{output}\n\n{diagnostic}"),
    ));
    messages
}

fn concise(mut messages: Vec<Message>) -> Vec<Message> {
    messages[0]
        .content
        .push_str("\n使用题面和给定 API 签名，提交最小且完整的实现。");
    messages
}

async fn compiled(
    code: String,
    work: &Path,
    options: &Options,
    deadline: Option<Instant>,
) -> Checked {
    let work = work.to_owned();
    let timeout = options.check_timeout;
    tokio::task::spawn_blocking(move || check::check(code, &work, timeout, deadline))
        .await
        .expect("compile worker failed")
}

struct Lane {
    draft: Draft,
    calls: Vec<Call>,
    early: Option<Checked>,
    feedback: Option<Vec<Message>>,
    restart: bool,
}

async fn candidate_lane(
    model: &Model,
    initial: &[Message],
    options: &Options,
    work: &Path,
    deadline: Option<Instant>,
    suite_done: &AtomicBool,
) -> Lane {
    let timeout = options.bounded().then_some(CODE_LIMIT);
    let mut calls = Vec::new();
    let mut answer = draft(model, initial, deadline, timeout, &mut calls).await;
    let restart = options.bounded() && options.rounds >= 4 && answer.status == "ATTEMPT_TIMEOUT";
    if restart {
        answer = draft(
            model,
            &concise(initial.to_vec()),
            deadline,
            timeout,
            &mut calls,
        )
        .await;
    }
    let mut early = None;
    let mut feedback = None;
    if let Some(code) = answer
        .code
        .as_ref()
        .filter(|_| !suite_done.load(Ordering::Acquire))
    {
        let checked = compiled(code.clone(), work, options, deadline).await;
        if checked.status == "COMPILE_ERROR"
            && options.rounds > 2
            && !restart
            && !suite_done.load(Ordering::Acquire)
        {
            let messages = repair(
                initial,
                &checked.code,
                checked.status,
                &checked.diagnostic,
                false,
            );
            answer = draft(model, &messages, deadline, timeout, &mut calls).await;
            feedback = Some(messages);
        }
        early = Some(checked);
    }
    Lane {
        draft: answer,
        calls,
        early,
        feedback,
        restart,
    }
}

async fn test_lane(
    model: &Model,
    prompt: &str,
    refs: &str,
    options: &Options,
    deadline: Option<Instant>,
    done: &AtomicBool,
) -> (SuiteReply, Vec<Call>, Option<String>) {
    let mut reply = verification::generate(
        model,
        prompt,
        refs,
        deadline,
        options.bounded().then_some(TEST_LIMIT),
        false,
        None,
    )
    .await;
    let mut history = Vec::new();
    let reason = if options.bounded()
        && options.rounds >= 4
        && !reply.call.retryable()
        && matches!(reply.status(), "VERIFY_NO_SUITE" | "ATTEMPT_TIMEOUT")
    {
        let reason = reply.status().to_owned();
        history.push(reply.call);
        reply = verification::generate(model, prompt, refs, deadline, Some(TEST_RETRY), true, None)
            .await;
        Some(reason)
    } else {
        None
    };
    done.store(true, Ordering::Release);
    (reply, history, reason)
}

enum Audit {
    Suite(Suite),
    Candidate(Draft),
    Regenerate,
}

async fn audit(
    model: &Model,
    mut messages: Vec<Message>,
    suite: &str,
    diagnostic: &str,
    deadline: Option<Instant>,
    timeout: Option<u64>,
    calls: &mut Vec<Call>,
) -> Audit {
    let last = messages.last_mut().unwrap();
    last.content.push_str(&format!(concat!(
        "\n先核对题面、输入和实际分支。测试输入没有触发它应覆盖的分支或准备代码错误时只返回 REGENERATE_SUITE。",
        "若仅是单行 assert_eq! 的期望值有误，返回 rust-test-edit 代码块。块内 JSON 对象以失败行号为键、正确期望值为字符串。",
        "只列出日志中的失败断言。若实现有误，{}\n当前生成测试如下，行号与日志一致：\n{}"
    ), EDIT_FORMAT, suite.lines().enumerate().map(|(i, line)| format!("{}: {line}", i + 2))
        .collect::<Vec<_>>().join("\n")));
    let (reply, call) = model.ask(&messages, deadline, timeout).await;
    let normalized = reply.trim().replace("\r\n", "\n");
    let result = if normalized == "REGENERATE_SUITE" {
        Audit::Regenerate
    } else if let Some((payload, complete)) = whole_fence(&EXPECTATION_EDIT, &normalized)
        .map(|s| (s, false))
        .or_else(|| whole_fence(&SUITE_EDIT, &normalized).map(|s| (s, true)))
    {
        verification::correct_expectations(suite, &payload, diagnostic, complete).map_or(
            Audit::Candidate(Draft {
                code: None,
                status: "VERIFY_DISAGREEMENT".into(),
                transport: false,
            }),
            Audit::Suite,
        )
    } else {
        Audit::Candidate(parse_candidate(&reply, &call, prior(&messages)))
    };
    calls.push(call);
    result
}

pub fn metrics(calls: &[Call]) -> Value {
    let sum = |select: fn(&Call) -> Option<u64>| {
        let values: Vec<_> = calls.iter().filter_map(select).collect();
        (
            (!values.is_empty()).then(|| values.iter().sum::<u64>()),
            values.len(),
        )
    };
    let (prompt, prompt_count) = sum(|c| c.prompt_tokens);
    let (completion, completion_count) = sum(|c| c.completion_tokens);
    let (total, total_count) = sum(|c| c.total_tokens);
    json!({"requests":calls.len(),"request_timeouts":calls.iter().filter(|c| c.status=="TIMEOUT").count(),
        "prompt_tokens":prompt,"prompt_tokens_reported_calls":prompt_count,"completion_tokens":completion,
        "completion_tokens_reported_calls":completion_count,"total_tokens":total,"total_tokens_reported_calls":total_count,
        "calls":calls})
}

pub async fn solve(prompt: &str, model: &Model, options: &Options) -> Result<Solution, String> {
    let start = Instant::now();
    let deadline = options
        .solve_timeout
        .map(Duration::from_secs)
        .map(|length| start.checked_add(length).ok_or("Invalid solve time budget"))
        .transpose()?;
    let work = tempfile::Builder::new()
        .prefix("rust-harness-")
        .tempdir()
        .map_err(|e| e.to_string())?;
    let path = work.path();
    fs::create_dir(path.join("src")).map_err(|e| e.to_string())?;
    fs::write(path.join("Cargo.toml"), check::manifest(prompt)?).map_err(|e| e.to_string())?;
    let docs = rustdocs::lookup(
        prompt,
        !options.no_rustdoc && options.variant != Variant::Skill,
        options.runtime_rustdoc,
        deadline,
    );
    let initial = vec![
        message(
            "system",
            format!(
                "{SOLVER_SYSTEM}\n\n{SKILL}\n{}",
                docs.context(prompt, false)
            ),
        ),
        message("user", prompt),
    ];
    let mut messages = initial.clone();
    let refs = docs.context(prompt, true);
    let rounds = if options.variant == Variant::Skill {
        1
    } else {
        options.rounds as usize
    };
    let code_limit = options.bounded().then_some(CODE_LIMIT);
    let verify = options.variant == Variant::Verified;
    let mut calls = Vec::new();
    let mut attempts = Vec::new();
    let mut failures = HashMap::<String, (&'static str, String)>::new();
    let mut suite = verify.then(|| Suite::public(prompt)).flatten();
    let mut suite_status = if suite.is_some() {
        "READY".to_owned()
    } else {
        "VERIFY_NO_SUITE".to_owned()
    };
    let mut pending = None;
    let mut early = None;
    let (mut early_compile, mut early_repair, mut initial_parallel) = (false, false, false);
    let (mut candidate_restart, mut candidate_transport, mut test_transport) =
        (false, false, false);
    let mut test_restart = None;
    if verify && suite.is_none() && rounds >= 2 {
        let (mut tests, mut first_tests) = if options.jobs == 2 {
            initial_parallel = true;
            let done = AtomicBool::new(false);
            let ((tests, first_tests, reason), lane) = tokio::join!(
                test_lane(model, prompt, &refs, options, deadline, &done),
                candidate_lane(model, &initial, options, path, deadline, &done),
            );
            test_restart = reason;
            early_compile = lane.early.is_some();
            early_repair = lane.feedback.is_some();
            candidate_restart = lane.restart;
            pending = Some(lane.draft);
            if let Some(feedback) = lane.feedback {
                let checked = lane.early.expect("early repair has a compile result");
                failures.insert(checked.code, (checked.status, checked.diagnostic));
                attempts.extend(checked.attempts);
                messages = feedback;
            } else {
                early = lane.early;
            }
            (tests, (first_tests, lane.calls))
        } else {
            let tests = verification::generate(
                model,
                prompt,
                &refs,
                deadline,
                options.bounded().then_some(TEST_LIMIT),
                false,
                None,
            )
            .await;
            (tests, (Vec::new(), Vec::new()))
        };
        let remaining = rounds.saturating_sub(first_tests.0.len() + first_tests.1.len() + 1);
        let hard_timeout =
            tests.call.status == "TIMEOUT" || first_tests.1.iter().any(|c| c.status == "TIMEOUT");
        let needed = if pending.as_ref().is_some_and(|d| d.code.is_some()) {
            1
        } else {
            2
        };
        if !hard_timeout && tests.suite.is_none() && test_restart.is_none() && remaining >= needed {
            test_transport = tests.call.retryable();
            if !test_transport
                && options.bounded()
                && matches!(tests.status(), "VERIFY_NO_SUITE" | "ATTEMPT_TIMEOUT")
            {
                test_restart = Some(tests.status().to_owned());
            }
            if test_transport || test_restart.is_some() {
                first_tests.0.push(tests.call);
                tests = verification::generate(
                    model,
                    prompt,
                    &refs,
                    deadline,
                    options.bounded().then_some(TEST_RETRY),
                    true,
                    None,
                )
                .await;
            }
        }
        let spare = rounds.saturating_sub(first_tests.0.len() + first_tests.1.len() + 1);
        if options.bounded()
            && test_transport
            && tests.status() == "ATTEMPT_TIMEOUT"
            && spare > 0
            && !early_repair
        {
            if let Some(code) = pending.as_ref().and_then(|d| d.code.as_ref()) {
                if early.is_none() {
                    early = Some(compiled(code.clone(), path, options, deadline).await);
                }
                if early
                    .as_ref()
                    .is_some_and(|checked| checked.status == "CHECK_OK")
                {
                    test_restart = Some("TRANSPORT_THEN_ATTEMPT_TIMEOUT".into());
                    first_tests.0.push(tests.call);
                    tests = verification::generate(
                        model,
                        prompt,
                        &refs,
                        deadline,
                        Some(TEST_RETRY),
                        true,
                        None,
                    )
                    .await;
                }
            }
        }
        suite_status = tests.status().to_owned();
        suite = tests.suite;
        calls.append(&mut first_tests.0);
        calls.push(tests.call);
        calls.append(&mut first_tests.1);
    } else if verify && suite.is_none() {
        suite_status = "VERIFY_NO_BUDGET".into();
    }
    let mut status = if calls.iter().any(|call| call.status == "TIMEOUT") {
        "TIMEOUT".into()
    } else if verify && suite.is_none() {
        suite_status.clone()
    } else {
        "NO_ANSWER".into()
    };
    let mut chosen = None;
    let mut checked_code = None;
    let mut counts = None;
    let mut suite_repaired = false;
    let mut suite_regenerated = false;
    let mut reviews = 0;
    let mut expectations = 0;
    let mut reused = 0;
    let mut full_reviewed = false;
    if status != "TIMEOUT" && (!verify || suite.is_some()) {
        while pending.is_some() || calls.len() < rounds {
            if deadline.is_some_and(|time| Instant::now() >= time) {
                break;
            }
            let answer = match pending.take() {
                Some(answer) => answer,
                None => draft(model, &messages, deadline, code_limit, &mut calls).await,
            };
            let Some(code) = answer.code else {
                status = answer.status;
                if calls.len() < rounds && status == "INVALID_EDIT" {
                    messages
                        .last_mut()
                        .unwrap()
                        .content
                        .push_str("\n上次局部修改无法应用。请返回完整 lib.rs。");
                    continue;
                }
                if calls.len() < rounds
                    && options.bounded()
                    && status == "ATTEMPT_TIMEOUT"
                    && !candidate_restart
                {
                    candidate_restart = true;
                    messages = concise(messages);
                    continue;
                }
                if calls.len() < rounds && verify && answer.transport && !candidate_transport {
                    candidate_transport = true;
                    messages = concise(messages);
                    continue;
                }
                break;
            };
            if options.variant == Variant::Skill {
                attempts.push(Attempt::new("UNCHECKED", "model", &code, String::new()));
                status = "OUTPUT".into();
                chosen = Some(code);
                break;
            }
            if let Some((previous, log)) = failures.get(&code) {
                reused += 1;
                attempts.push(Attempt::new(
                    "REPEATED_CANDIDATE",
                    "memory",
                    &code,
                    log.clone(),
                ));
                messages = repair(&initial, &code, previous, log, false);
                status = (*previous).into();
                continue;
            }
            let checked = if checked_code.as_ref() == Some(&code) {
                Checked {
                    code,
                    status: "CHECK_OK",
                    diagnostic: String::new(),
                    attempts: Vec::new(),
                }
            } else {
                checked_code = None;
                match early.take() {
                    Some(checked) => checked,
                    None => compiled(code, path, options, deadline).await,
                }
            };
            attempts.extend(checked.attempts);
            let code = checked.code;
            status = checked.status.into();
            if matches!(checked.status, "CHECK_ERROR" | "CHECK_TIMEOUT") {
                break;
            }
            if checked.status != "CHECK_OK" {
                messages = repair(&initial, &code, checked.status, &checked.diagnostic, false);
                failures.insert(code, (checked.status, checked.diagnostic));
                continue;
            }
            let Some(current) = suite.as_ref() else {
                chosen = Some(code.clone());
                if options.variant == Variant::Fast || full_reviewed || calls.len() == rounds {
                    break;
                }
                full_reviewed = true;
                messages = initial.clone();
                messages.extend([
                    message("assistant", code),
                    message(
                        "user",
                        "Cargo 编译通过。复核题面边界、失败路径、资源和并发语义，返回完整 lib.rs。",
                    ),
                ]);
                continue;
            };
            checked_code = Some(code.clone());
            let (verdict, log, observed) =
                verification::run(path, current, options.verify_timeout, deadline);
            status = verdict.into();
            suite_status = status.clone();
            counts = Some(observed);
            attempts.push(Attempt::new(verdict, "verification", &code, log.clone()));
            if verdict == "BEHAVIOR_TESTS_PASS" {
                chosen = Some(code);
                break;
            }
            if !matches!(verdict, "VERIFY_TEST_FAIL" | "VERIFY_TEST_COMPILE_ERROR") {
                break;
            }
            let timeout = options.bounded().then_some(REVIEW_LIMIT);
            if let Some(generated) = &current.generated {
                if verdict == "VERIFY_TEST_COMPILE_ERROR" {
                    if let Some(error) = verification::independent_error(
                        prompt,
                        path,
                        current,
                        &log,
                        options.verify_timeout,
                        deadline,
                    ) {
                        if !suite_repaired && calls.len() < rounds {
                            suite_repaired = true;
                            let reply = verification::generate(
                                model,
                                prompt,
                                &refs,
                                deadline,
                                timeout,
                                false,
                                Some((generated, &error)),
                            )
                            .await;
                            calls.push(reply.call);
                            if let Some(replacement) = reply.suite {
                                suite = Some(replacement);
                                pending = Some(Draft {
                                    code: Some(code),
                                    status: "OK".into(),
                                    transport: false,
                                });
                                failures.clear();
                                continue;
                            }
                        }
                        status = "VERIFY_TEST_INVALID".into();
                        break;
                    }
                } else if calls.len() < rounds
                    && (reviews == 0 || (reviews == 1 && expectations == 1))
                {
                    reviews += 1;
                    let feedback = repair(&initial, &code, verdict, &log, true);
                    let audited = audit(
                        model, feedback, generated, &log, deadline, timeout, &mut calls,
                    )
                    .await;
                    let replacement = match audited {
                        Audit::Suite(suite) => {
                            expectations += 1;
                            suite_repaired = true;
                            Some(suite)
                        }
                        Audit::Candidate(answer) => {
                            pending = Some(answer);
                            None
                        }
                        Audit::Regenerate if !suite_regenerated && calls.len() < rounds => {
                            suite_regenerated = true;
                            let fresh = verification::generate(
                                model,
                                prompt,
                                &refs,
                                deadline,
                                options.bounded().then_some(TEST_RETRY),
                                true,
                                None,
                            )
                            .await;
                            status = fresh.status().to_owned();
                            calls.push(fresh.call);
                            if fresh.suite.is_none() {
                                break;
                            }
                            fresh.suite
                        }
                        Audit::Regenerate => {
                            status = "VERIFY_DISAGREEMENT".into();
                            break;
                        }
                    };
                    if let Some(replacement) = replacement {
                        suite = Some(replacement);
                        pending = Some(Draft {
                            code: Some(code),
                            status: "OK".into(),
                            transport: false,
                        });
                        failures.clear();
                        continue;
                    }
                }
            }
            messages = repair(&initial, &code, verdict, &log, false);
            failures.insert(code, (verdict, log));
        }
    }
    if calls.iter().any(|c| c.status == "TIMEOUT") {
        status = "TIMEOUT".into();
    } else if chosen.is_none() && deadline.is_some_and(|time| Instant::now() >= time) {
        status = "SOLVE_TIMEOUT".into();
    }
    let mut report = metrics(&calls);
    let variant = options
        .variant
        .to_possible_value()
        .unwrap()
        .get_name()
        .to_owned();
    let output_check = if chosen.is_some() && verify {
        Some("BEHAVIOR_TESTS_PASS")
    } else if chosen.is_some() && options.variant != Variant::Skill {
        Some("CHECK_OK")
    } else {
        attempts
            .iter()
            .rev()
            .find(|a| a.source == "model")
            .map(|a| a.check)
    };
    report.as_object_mut().unwrap().extend(json!({
        "variant":variant,"round_limit":rounds,"status":status,"output_check":output_check,
        "solve_seconds":start.elapsed().as_secs_f64(),"solve_timeout":options.solve_timeout,"jobs":options.jobs,
        "initial_parallel":initial_parallel,"early_compile":early_compile,"early_compile_repair":early_repair,
        "local_repairs":attempts.iter().filter(|a| a.source=="rustc" && a.check=="CHECK_OK").count(),
        "transport_retries":{"verification":u8::from(test_transport),"candidate":u8::from(candidate_transport)},
        "attempt_restarts":{"verification":test_restart,"candidate":candidate_restart},
        "suite_repaired":suite_repaired,"suite_regenerated":suite_regenerated,
        "behavior_reviewed":reviews>0,"expectation_repairs":expectations,"reused_failures":reused,
        "rustdoc":docs,"config":model.config()
    }).as_object().unwrap().clone());
    if verify {
        if suite_status == "READY" {
            suite_status = "VERIFY_NOT_RUN".into();
        }
        report["verification"] = json!({"status":suite_status,"source":suite.as_ref().map_or("model", |s| s.source),
            "counts":counts,"code_sha256":chosen.as_ref().map(|code| format!("{:x}",Sha256::digest(code)))});
    }
    Ok(Solution {
        code: chosen,
        report,
        attempts,
        suite,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_source_edits() {
        assert_eq!(
            apply_source_edits("a b c\n", r#"[{"old":"b","new":"B"}]"#).as_deref(),
            Some("a B c\n")
        );
        assert!(apply_source_edits("aaa", r#"[{"old":"aa","new":"B"}]"#).is_none());
        assert!(
            apply_source_edits("abc", r#"[{"old":"ab","new":"1"},{"old":"bc","new":"2"}]"#)
                .is_none()
        );
    }

    #[test]
    fn only_rewrites_reported_assertions() {
        let suite =
            "#[test]\nfn case() {\n    assert_eq!(x, Some(&7));\n    assert_eq!(y, Some(7));\n}\n";
        let diagnostic = "panicked at tests\\harness_behavior.rs:4:5";
        let result =
            verification::correct_expectations(suite, r#"{"4":"Some(&107)"}"#, diagnostic, false)
                .unwrap();
        assert!(result.code.contains("assert_eq!(x, Some(&107));"));
        assert!(verification::correct_expectations(
            suite,
            r#"{"5":"Some(107)"}"#,
            diagnostic,
            false
        )
        .is_none());
    }
}
