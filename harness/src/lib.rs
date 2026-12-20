mod check;
mod exec;
pub mod model;
pub mod process;
mod rustdocs;
mod verification;

use std::{
    collections::HashMap,
    fs,
    future::Future,
    io,
    path::{Path, PathBuf},
    pin::Pin,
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
use tokio::sync::oneshot;

use check::{Attempt, Checked};
use model::{message, Call, Message, Model};
use verification::{fenced, Suite, SuiteReply};

pub const BASE_SYSTEM: &str = "你是 Rust 程序员，只输出 lib.rs";
const SOLVER_SYSTEM: &str = concat!(
    "你是 Rust 程序员，默认只输出 lib.rs。收到修复请求时按要求的格式返回修改。",
    "如需运行 Cargo，请使用请求提供的结构化工具。首次调用工具时优先传入完整候选 lib.rs，",
    "包含题面全部公开入口；有可用实现时直接提交。最终正文只包含源码，不写工具调用标记。"
);
const SKILL: &str = include_str!("rust_skill.txt");
const TEST_LIMIT: u64 = 95;
const TEST_RETRY: u64 = 75;
const REVIEW_LIMIT: u64 = 65;
const DELIVERY_RESERVE: Duration = Duration::from_secs(5);
const RETRY_DELAY: Duration = Duration::from_millis(500);
const MIN_FOLLOWUP: Duration = Duration::from_secs(10);
const MIN_TOOL_ROUND: Duration = Duration::from_secs(60);
const MIN_DELAYED_RETRY: Duration = Duration::from_secs(25);
const TOOL_FOLLOWUP_REASONING_LIMIT: Duration = Duration::from_secs(45);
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
    /// Maximum total model requests per task, including test generation and retries.
    #[arg(long, default_value_t = 12, value_parser = clap::value_parser!(u64).range(1..))]
    pub rounds: u64,
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u64).range(1..=2))]
    pub jobs: u64,
    #[arg(long, default_value_t = 45, value_parser = clap::value_parser!(u64).range(1..))]
    pub check_timeout: u64,
    #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u64).range(1..))]
    pub verify_timeout: u64,
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..))]
    pub solve_timeout: Option<u64>,
    /// Recover once from a candidate stream with no incoming data for this many seconds (0 disables).
    #[arg(long, default_value_t = 120)]
    pub candidate_idle_timeout: u64,
    /// Recover once from a reasoning-only draft, including shorter tool follow-ups (0 disables).
    #[arg(long, default_value_t = 120)]
    pub candidate_reasoning_timeout: u64,
    /// Start one backup verification request after this delay when the candidate has compiled, or 0 to disable.
    #[arg(long, default_value_t = 45, value_parser = clap::value_parser!(u64).range(0..95))]
    pub test_hedge_after: u64,
    #[arg(long)]
    pub no_rustdoc: bool,
    #[arg(long)]
    pub runtime_rustdoc: bool,
    /// Disable the model's restricted Cargo exec function.
    #[arg(long)]
    pub no_exec_tool: bool,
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
    retryable: bool,
}

fn parse_candidate(reply: &str, call: &Call, prior: Option<&str>) -> Draft {
    if call.status != "OK" {
        return Draft {
            code: None,
            status: call.status.clone(),
            retryable: call.retryable(),
        };
    }
    let text = reply.trim().replace("\r\n", "\n");
    if let Some(edit) = whole_fence(&SOURCE_EDIT, &text) {
        let code = prior.and_then(|prior| apply_source_edits(prior, &edit));
        return Draft {
            status: if code.is_some() { "OK" } else { "INVALID_EDIT" }.into(),
            code,
            retryable: false,
        };
    }
    let code = extract_code(&text);
    if [&text, &code].iter().any(|value| {
        ["<tool_call", "<function=", "<parameter="]
            .iter()
            .any(|tag| value.starts_with(tag))
    }) {
        return Draft {
            code: None,
            status: "TOOL_MARKUP".into(),
            retryable: false,
        };
    }
    Draft {
        status: if code.is_empty() { "NO_ANSWER" } else { "OK" }.into(),
        code: (!code.is_empty()).then_some(code),
        retryable: false,
    }
}

async fn draft(
    model: &Model,
    messages: &mut Vec<Message>,
    options: &Options,
    deadline: Option<Instant>,
    tools: bool,
    prior: Option<&str>,
    calls: &mut Vec<Call>,
) -> Draft {
    let idle = Duration::from_secs(options.candidate_idle_timeout);
    let idle = (options.bounded()
        && options.rounds >= 3
        && options.rounds as usize > calls.len() + 1
        && !idle.is_zero()
        && calls.iter().all(|call| !call.retryable())
        && has_time(deadline, idle.saturating_add(MIN_DELAYED_RETRY)))
    .then_some(idle);
    let window = Duration::from_secs(options.candidate_reasoning_timeout);
    let reasoning_window = if !options.bounded()
        || options.rounds as usize <= calls.len() + 1
        || window.is_zero()
        || calls.iter().any(|call| call.status == "REASONING_ONLY")
    {
        None
    } else if messages
        .iter()
        .rev()
        .take_while(|message| message.role != "assistant")
        .any(|message| message.role == "tool")
    {
        let remaining = deadline
            .map(|end| end.saturating_duration_since(Instant::now()))
            .unwrap_or_default();
        let followup = window
            .min(TOOL_FOLLOWUP_REASONING_LIMIT)
            .min(remaining.saturating_sub(MIN_DELAYED_RETRY));
        (followup >= window.min(Duration::from_secs(8))).then_some(followup)
    } else {
        (messages.len() == 2
            && options.rounds >= 3
            && calls.iter().all(|call| !call.retryable())
            && has_time(deadline, window.saturating_add(Duration::from_secs(90))))
        .then_some(window)
    };
    let (reply, mut call) = model
        .ask_with_tools(messages, deadline, None, tools, idle, reasoning_window)
        .await;
    let result = if call.status == "OK" && !reply.tool_calls.is_empty() {
        Draft {
            code: None,
            status: "TOOL_CALLS".into(),
            retryable: false,
        }
    } else if tools
        && matches!(call.detail.as_deref(), Some("HTTP 400" | "HTTP 422"))
        && messages.iter().all(|message| message.tool_calls.is_empty())
    {
        Draft {
            code: None,
            status: "EXEC_UNSUPPORTED".into(),
            retryable: false,
        }
    } else {
        parse_candidate(reply.text(), &call, prior)
    };
    if call.status == "OK" {
        messages.push(reply.assistant());
    }
    if result.status == "TOOL_MARKUP" {
        call.status = result.status.clone();
    }
    calls.push(call);
    result
}

fn repair(
    history: &[Message],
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
    let mut messages = history.to_vec();
    let latest = history.last().and_then(|last| last.content.as_deref());
    let candidate = if latest.is_some_and(|text| extract_code(text) == code) {
        String::new()
    } else {
        format!("\n\n当前候选源码：\n{code}")
    };
    messages.push(message(
        "user",
        format!("{guidance}{output}\n\n{diagnostic}{candidate}"),
    ));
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
    messages: Vec<Message>,
    repaired: bool,
    transport_retried: bool,
    tool_executions: usize,
    tool_checkpoint: Option<String>,
}

async fn candidate_lane(
    model: &Model,
    initial: &[Message],
    prompt: &str,
    options: &Options,
    work: &Path,
    deadline: Option<Instant>,
    suite_done: &AtomicBool,
) -> Lane {
    let mut calls = Vec::new();
    let mut messages = initial.to_vec();
    let mut tools = !options.no_exec_tool && options.rounds > 2;
    let mut answer = draft(
        model,
        &mut messages,
        options,
        deadline,
        tools,
        None,
        &mut calls,
    )
    .await;
    let transport_retried =
        answer.retryable && options.rounds > 2 && deadline.is_none_or(|time| Instant::now() < time);
    if transport_retried {
        if answer.status == "UPSTREAM_IDLE" {
            tools = false;
            request_final_source(&mut messages);
        }
        if answer.status == "REASONING_ONLY" {
            request_short_draft(&mut messages);
        }
        pause_before_retry(deadline).await;
        answer = draft(
            model,
            &mut messages,
            options,
            deadline,
            tools && options.rounds > 3,
            None,
            &mut calls,
        )
        .await;
    }
    let test_reserve = if options.bounded() && options.rounds >= 4 {
        2
    } else {
        1
    };
    let mut tool_executions = 0;
    let mut tool_checkpoint = None;
    while tool_executions < 2
        && answer.status == "TOOL_CALLS"
        && !suite_done.load(Ordering::Acquire)
        && options.rounds as usize > calls.len() + test_reserve
    {
        let Some([call]) = messages.last().map(|last| last.tool_calls.as_slice()) else {
            break;
        };
        if call.id.is_empty() || !exec::is_cargo_check(call) {
            break;
        }
        let id = call.id.clone();
        let outcome = exec::run(call, work, None, options, deadline).await;
        tool_executions += 1;
        remember_tool_candidate(&mut tool_checkpoint, outcome.checked_source, prompt);
        let mut result = message("tool", outcome.content);
        result.tool_call_id = Some(id);
        messages.push(result);
        if options.bounded() && has_time(deadline, MIN_FOLLOWUP) {
            if let Some(code) = &tool_checkpoint {
                answer = Draft {
                    code: Some(code.clone()),
                    status: "OK".into(),
                    retryable: false,
                };
                break;
            }
        }
        let followup_deadline = if tool_checkpoint.is_some() {
            deadline.and_then(|end| end.checked_sub(DELIVERY_RESERVE))
        } else {
            deadline
        };
        if !has_time(followup_deadline, MIN_FOLLOWUP) {
            answer = followup_budget();
            break;
        }
        let tools_available = has_time(followup_deadline, MIN_TOOL_ROUND);
        if !tools_available {
            request_final_source(&mut messages);
        }
        answer = draft(
            model,
            &mut messages,
            options,
            followup_deadline,
            tools && tools_available && options.rounds as usize > calls.len() + test_reserve + 1,
            None,
            &mut calls,
        )
        .await;
    }
    let mut early = None;
    let mut repaired = false;
    if let Some(code) = answer
        .code
        .as_ref()
        .filter(|_| !suite_done.load(Ordering::Acquire))
    {
        let checked = compiled(code.clone(), work, options, deadline).await;
        if checked.status == "COMPILE_ERROR"
            && options.rounds as usize > calls.len() + test_reserve
            && !suite_done.load(Ordering::Acquire)
        {
            messages = repair(
                &messages,
                &checked.code,
                checked.status,
                &checked.diagnostic,
                false,
            );
            answer = draft(
                model,
                &mut messages,
                options,
                deadline,
                tools && options.rounds as usize > calls.len() + test_reserve + 1,
                Some(&checked.code),
                &mut calls,
            )
            .await;
            repaired = true;
        }
        early = Some(checked);
    }
    Lane {
        draft: answer,
        calls,
        early,
        messages,
        repaired,
        transport_retried,
        tool_executions,
        tool_checkpoint,
    }
}

fn has_time(deadline: Option<Instant>, minimum: Duration) -> bool {
    deadline.is_none_or(|end| end.saturating_duration_since(Instant::now()) >= minimum)
}

fn followup_budget() -> Draft {
    Draft {
        code: None,
        status: "FOLLOWUP_BUDGET".into(),
        retryable: false,
    }
}

fn request_final_source(messages: &mut Vec<Message>) {
    messages.push(message(
        "user",
        "时间有限，请直接返回完整且可编译的 lib.rs，只输出 Rust 源码。",
    ));
}

fn request_short_draft(messages: &mut Vec<Message>) {
    messages.push(message("user", "请缩短推理，优先交付一个简单、完整的 lib.rs。若调用 Cargo 工具，直接传入包含全部公开接口的候选源码。"));
}

fn remember_tool_candidate(
    checkpoint: &mut Option<String>,
    source: Option<String>,
    prompt: &str,
) -> bool {
    if let Some(source) = source.filter(|code| verification::complete_candidate(prompt, code)) {
        *checkpoint = Some(source);
        return true;
    }
    false
}

async fn pause_before_retry(deadline: Option<Instant>) {
    let delay = deadline.map_or(RETRY_DELAY, |end| {
        RETRY_DELAY.min(end.saturating_duration_since(Instant::now()))
    });
    tokio::time::sleep(delay).await;
}

async fn test_lane(
    model: &Model,
    prompt: &str,
    refs: &str,
    options: &Options,
    deadline: Option<Instant>,
    signals: TestSignals<'_>,
) -> (SuiteReply, Vec<Call>, Option<String>) {
    let started = Instant::now();
    let primary = verification::generate(
        model,
        prompt,
        refs,
        deadline,
        options.bounded().then_some(TEST_LIMIT),
        false,
        None,
    );
    tokio::pin!(primary);
    let eligible = options.bounded() && options.rounds >= 4 && options.test_hedge_after > 0;
    let gate = async {
        if !eligible || !signals.candidate_ready.await.unwrap_or(false) {
            return false;
        }
        let delay = Duration::from_secs(options.test_hedge_after).saturating_sub(started.elapsed());
        tokio::time::sleep(delay).await;
        // Leave time for real verification and avoid starting a backup as the first attempt expires.
        started.elapsed() + Duration::from_secs(5)
            < Duration::from_secs(TEST_LIMIT.min(model.timeout_seconds()))
            && deadline.is_some_and(|end| {
                end.saturating_duration_since(Instant::now()) >= Duration::from_secs(12)
            })
    };
    let mut reply = tokio::select! {
        biased;
        reply = &mut primary => reply,
        permitted = gate => {
            if permitted {
                let backup = verification::generate(model, prompt, refs, deadline, Some(TEST_RETRY), false, None);
                let result = race_test_requests(primary.as_mut(), backup, started).await;
                signals.done.store(true, Ordering::Release);
                return result;
            }
            primary.await
        }
    };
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
    signals.done.store(true, Ordering::Release);
    (reply, history, reason)
}

struct TestSignals<'a> {
    candidate_ready: oneshot::Receiver<bool>,
    done: &'a AtomicBool,
}

fn canceled_test(started: Instant) -> Call {
    Call {
        status: "HEDGE_CANCELED".into(),
        detail: Some("An independent verification request already returned a test suite".into()),
        seconds: started.elapsed().as_secs_f64(),
        ..Call::default()
    }
}

async fn race_test_requests(
    mut primary: Pin<&mut impl Future<Output = SuiteReply>>,
    backup: impl Future<Output = SuiteReply>,
    primary_started: Instant,
) -> (SuiteReply, Vec<Call>, Option<String>) {
    let backup_started = Instant::now();
    let started = AtomicBool::new(false);
    let backup = async {
        started.store(true, Ordering::Release);
        backup.await
    };
    tokio::pin!(backup);
    tokio::select! {
        reply = &mut primary => {
            if reply.suite.is_some() || reply.call.status == "TIMEOUT" {
                let started = started.load(Ordering::Acquire);
                let history = started.then(|| canceled_test(backup_started)).into_iter().collect();
                return (reply, history, started.then(|| "HEDGE_PRIMARY".into()));
            }
            let backup = backup.await;
            let reason = if backup.suite.is_some() { "HEDGE_BACKUP" } else { "HEDGE_NO_SUITE" };
            (backup, vec![reply.call], Some(reason.into()))
        }
        reply = &mut backup => {
            if reply.suite.is_some() {
                return (reply, vec![canceled_test(primary_started)], Some("HEDGE_BACKUP".into()));
            }
            let primary = primary.await;
            let reason = if primary.suite.is_some() { "HEDGE_PRIMARY" } else { "HEDGE_NO_SUITE" };
            (primary, vec![reply.call], Some(reason.into()))
        }
    }
}

enum Audit {
    Suite(Suite),
    Candidate(Draft),
    Regenerate,
}

fn validation_request_failed(status: &str) -> bool {
    matches!(
        status,
        "API_ERROR" | "ATTEMPT_TIMEOUT" | "CLIENT_TIMEOUT" | "UPSTREAM_IDLE"
    )
}

async fn audit(
    model: &Model,
    messages: &mut Vec<Message>,
    code: &str,
    suite: &str,
    diagnostic: &str,
    deadline: Option<Instant>,
    calls: &mut Vec<Call>,
) -> Audit {
    let last = messages.last_mut().unwrap();
    last.content.get_or_insert_with(String::new).push_str(&format!(concat!(
        "\n先核对题面、输入和实际分支。测试输入没有触发它应覆盖的分支或准备代码错误时只返回 REGENERATE_SUITE。",
        "若仅是 assert_eq! 的期望值有误，根据题面和测试输入独立算出期望值，再返回 rust-test-edit 代码块。",
        "JSON 使用日志中 assert_eq! 的起始行号为键，完整的新期望表达式为字符串，例如 {{\"12\":\"(2.0, -4.0)\"}}。",
        "保留原期望值的构造函数与结构，只修正字面量，不改测试输入或实际值表达式。",
        "只列出日志中的失败断言。若实现有误，{}\n当前生成测试如下，行号与日志一致：\n{}"
    ), EDIT_FORMAT, suite.lines().enumerate().map(|(i, line)| format!("{}: {line}", i + 2))
        .collect::<Vec<_>>().join("\n")));
    let (reply, call) = model
        .ask(messages, deadline, deadline.map(|_| REVIEW_LIMIT))
        .await;
    let normalized = reply.text().trim().replace("\r\n", "\n");
    let mut expectation_edits = EXPECTATION_EDIT.captures_iter(&normalized);
    let expectation_edit = expectation_edits.next().and_then(|edit| {
        expectation_edits
            .next()
            .is_none()
            .then(|| edit[1].to_owned())
    });
    let result = if normalized == "REGENERATE_SUITE" {
        Audit::Regenerate
    } else if let Some((payload, complete)) = expectation_edit
        .or_else(|| {
            extract_code(&normalized)
                .strip_prefix("rust-test-edit\n")
                .map(str::to_owned)
        })
        .map(|s| (s, false))
        .or_else(|| whole_fence(&SUITE_EDIT, &normalized).map(|s| (s, true)))
    {
        verification::correct_expectations(suite, &payload, diagnostic, complete)
            .map_or(Audit::Regenerate, Audit::Suite)
    } else {
        let candidate = parse_candidate(reply.text(), &call, Some(code));
        if call.status == "OK" && candidate.code.is_none() {
            Audit::Regenerate
        } else {
            Audit::Candidate(candidate)
        }
    };
    if call.status == "OK" {
        messages.push(reply.assistant());
    }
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
    let (cached, cached_count) = sum(|c| c.cached_tokens);
    json!({"requests":calls.len(),"request_timeouts":calls.iter().filter(|c| c.status=="TIMEOUT").count(),
        "prompt_tokens":prompt,"prompt_tokens_reported_calls":prompt_count,"completion_tokens":completion,
        "completion_tokens_reported_calls":completion_count,"total_tokens":total,"total_tokens_reported_calls":total_count,
        "cached_tokens":cached,"cached_tokens_reported_calls":cached_count,"calls":calls})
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
    let (mut test_transport, mut candidate_transport) = (false, false);
    let mut test_restart = None;
    let mut generated_failures = 0;
    let mut tool_executions = 0;
    let mut tool_checkpoint = None;
    if verify && suite.is_none() && rounds >= 2 {
        let (mut tests, mut first_tests) = if options.jobs == 2 {
            initial_parallel = true;
            let done = AtomicBool::new(false);
            let (candidate_ready, receiver) = oneshot::channel();
            let ((tests, first_tests, reason), lane) = tokio::join!(
                test_lane(
                    model,
                    prompt,
                    &refs,
                    options,
                    deadline,
                    TestSignals {
                        candidate_ready: receiver,
                        done: &done,
                    }
                ),
                async {
                    let lane =
                        candidate_lane(model, &initial, prompt, options, path, deadline, &done)
                            .await;
                    let ready = !lane.repaired
                        && lane
                            .early
                            .as_ref()
                            .is_some_and(|checked| checked.status == "CHECK_OK");
                    let _ = candidate_ready.send(ready);
                    lane
                },
            );
            test_restart = reason;
            early_compile = lane.early.is_some();
            early_repair = lane.repaired;
            candidate_transport = lane.transport_retried;
            tool_executions = lane.tool_executions;
            tool_checkpoint = lane.tool_checkpoint;
            pending = Some(lane.draft);
            messages = lane.messages;
            if lane.repaired {
                let checked = lane.early.expect("early repair has a compile result");
                failures.insert(checked.code, (checked.status, checked.diagnostic));
                attempts.extend(checked.attempts);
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
            if !test_transport && matches!(tests.status(), "VERIFY_NO_SUITE" | "ATTEMPT_TIMEOUT") {
                test_restart = Some(tests.status().to_owned());
            }
            if test_transport || test_restart.is_some() {
                first_tests.0.push(tests.call);
                if test_transport {
                    pause_before_retry(deadline).await;
                }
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
        generated_failures = first_tests
            .0
            .iter()
            .filter(|call| !matches!(call.status.as_str(), "OK" | "HEDGE_CANCELED"))
            .count()
            + usize::from(tests.suite.is_none());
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
    let mut edit_base = if early_repair {
        attempts
            .iter()
            .find(|attempt| attempt.source == "model")
            .map(|attempt| attempt.code.clone())
    } else {
        None
    };
    let mut tools = !options.no_exec_tool && options.variant != Variant::Skill;
    let retry_after_suite = status != "TIMEOUT"
        && initial_parallel
        && candidate_transport
        && suite.is_some()
        && pending.as_ref().is_some_and(|draft| draft.retryable)
        && calls.len() < rounds
        && has_time(deadline, MIN_DELAYED_RETRY);
    if retry_after_suite {
        pending = None;
        tools = false;
        request_final_source(&mut messages);
    }
    let checkpoint_allowed = options.bounded() && suite.is_none() && generated_failures >= 2;
    let mut used_tool_checkpoint = false;
    let mut tools_unsupported = false;
    let mut recovered_tool_markup = false;
    let mut local_test_repairs = 0;
    let mut tried_fixture_replay = false;
    let mut compile_only = false;
    let mut fallback_request_status = None;
    if status != "TIMEOUT" && (!verify || suite.is_some() || generated_failures >= 2) {
        while pending.is_some() || calls.len() < rounds {
            if deadline.is_some_and(|time| Instant::now() >= time) {
                break;
            }
            let answer = match pending.take() {
                Some(answer) => answer,
                None => {
                    let following_tool = messages
                        .last()
                        .is_some_and(|message| message.role == "tool");
                    let answer_deadline = if checkpoint_allowed && tool_checkpoint.is_some() {
                        deadline.and_then(|end| end.checked_sub(DELIVERY_RESERVE))
                    } else {
                        deadline
                    };
                    if following_tool && !has_time(answer_deadline, MIN_FOLLOWUP) {
                        status = "FOLLOWUP_BUDGET".into();
                        break;
                    }
                    let allow_tools = tools
                        && calls.len() + 1 < rounds
                        && (!following_tool || has_time(answer_deadline, MIN_TOOL_ROUND));
                    if following_tool && !allow_tools && tools {
                        request_final_source(&mut messages);
                    }
                    draft(
                        model,
                        &mut messages,
                        options,
                        answer_deadline,
                        allow_tools,
                        edit_base.as_deref(),
                        &mut calls,
                    )
                    .await
                }
            };
            if answer.status == "TOOL_CALLS" {
                let requested = messages
                    .last()
                    .map(|last| last.tool_calls.clone())
                    .unwrap_or_default();
                if requested.is_empty() || requested.iter().any(|call| call.id.is_empty()) {
                    status = "INVALID_TOOL_CALL".into();
                    break;
                }
                if calls.len() >= rounds {
                    status = "TOOL_BUDGET_EXHAUSTED".into();
                    break;
                }
                for (index, call) in requested.into_iter().enumerate() {
                    let content = if index == 0 {
                        tool_executions += 1;
                        let outcome =
                            exec::run(&call, path, suite.as_ref(), options, deadline).await;
                        let saved = remember_tool_candidate(
                            &mut tool_checkpoint,
                            outcome.checked_source,
                            prompt,
                        );
                        if saved
                            && options.bounded()
                            && suite.is_some()
                            && has_time(deadline, MIN_FOLLOWUP)
                        {
                            if let Some(code) = tool_checkpoint
                                .as_ref()
                                .filter(|code| !failures.contains_key(*code))
                            {
                                pending = Some(Draft {
                                    code: Some(code.clone()),
                                    status: "OK".into(),
                                    retryable: false,
                                });
                            }
                        }
                        outcome.content
                    } else {
                        json!({"status":"EXEC_ERROR","diagnostic":"One Cargo command per tool turn"}).to_string()
                    };
                    let mut result = message("tool", content);
                    result.tool_call_id = Some(call.id);
                    messages.push(result);
                }
                continue;
            }
            let Some(code) = answer.code else {
                status = answer.status;
                if status == "TOOL_MARKUP" && !recovered_tool_markup && calls.len() < rounds {
                    recovered_tool_markup = true;
                    tools = false;
                    messages.push(message("user", "上个回复是工具调用标记。现在直接返回完整且可编译的 lib.rs，只输出 Rust 源码。"));
                    continue;
                }
                if status == "EXEC_UNSUPPORTED" && tools && calls.len() < rounds {
                    tools = false;
                    tools_unsupported = true;
                    continue;
                }
                if calls.len() < rounds && status == "INVALID_EDIT" {
                    messages.push(message("user", "上次局部修改无法应用。请返回完整 lib.rs。"));
                    continue;
                }
                if answer.retryable
                    && (status == "REASONING_ONLY" || !candidate_transport)
                    && calls.len() < rounds
                    && has_time(deadline, MIN_FOLLOWUP)
                {
                    candidate_transport |= status != "REASONING_ONLY";
                    if status == "UPSTREAM_IDLE" {
                        tools = false;
                        request_final_source(&mut messages);
                    }
                    if status == "REASONING_ONLY" {
                        request_short_draft(&mut messages);
                    }
                    pause_before_retry(deadline).await;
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
                edit_base = Some(code.clone());
                messages = repair(&messages, &code, previous, log, false);
                messages.last_mut().unwrap().content.get_or_insert_with(String::new).push_str(
                    "\n刚提交的代码与已失败的版本相同，本轮复用了该诊断。请明确改动触发错误的代码，或根据题面选择另一种实现。",
                );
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
            edit_base = Some(code.clone());
            status = checked.status.into();
            if matches!(checked.status, "CHECK_ERROR" | "CHECK_TIMEOUT") {
                break;
            }
            if checked.status != "CHECK_OK" {
                messages = repair(&messages, &code, checked.status, &checked.diagnostic, false);
                failures.insert(code, (checked.status, checked.diagnostic));
                continue;
            }
            let Some(current) = suite.as_ref() else {
                chosen = Some(code.clone());
                if verify {
                    compile_only = true;
                    status = "GENERATED_TESTS_SKIPPED".into();
                    break;
                }
                if options.variant == Variant::Fast || full_reviewed || calls.len() == rounds {
                    break;
                }
                full_reviewed = true;
                messages.push(message("user", format!(
                    "Cargo 编译通过。复核题面边界、失败路径、资源和并发语义，返回完整 lib.rs。当前候选：\n{code}"
                )));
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
            if verdict == "VERIFY_TIMEOUT"
                && current.generated.is_some()
                && verification::execution_hung(&log)
                && !suite_regenerated
                && calls.len() < rounds
                && has_time(deadline, MIN_DELAYED_RETRY)
            {
                suite_regenerated = true;
                generated_failures += 1;
                let fresh = verification::generate(
                    model,
                    &format!(
                        "{prompt}\n\n上一份自生成测试在执行时阻塞。重新按原题写有界测试；不依赖平台的锁调度，不持锁阻塞等待另一个线程或再次获取同一把锁。"
                    ),
                    &refs,
                    deadline.and_then(|end| end.checked_sub(MIN_FOLLOWUP)),
                    Some(TEST_RETRY),
                    false,
                    None,
                )
                .await;
                let request_status = fresh.call.status.clone();
                calls.push(fresh.call);
                if let Some(replacement) = fresh.suite {
                    suite = Some(replacement);
                    pending = Some(Draft {
                        code: Some(code),
                        status: "OK".into(),
                        retryable: false,
                    });
                    failures.clear();
                    continue;
                }
                if validation_request_failed(&request_status)
                    && has_time(deadline, Duration::from_secs(1))
                {
                    fallback_request_status = Some(request_status);
                    chosen = Some(code);
                    break;
                }
            }
            if !matches!(verdict, "VERIFY_TEST_FAIL" | "VERIFY_TEST_COMPILE_ERROR") {
                break;
            }
            let timeout = options.bounded().then_some(REVIEW_LIMIT);
            if let Some(generated) = &current.generated {
                if verdict == "VERIFY_TEST_FAIL"
                    && !tried_fixture_replay
                    && has_time(deadline, Duration::from_secs(5))
                {
                    tried_fixture_replay = true;
                    if let Some(replacement) =
                        verification::repair_fixture_assertion(path, current, &log, deadline)
                    {
                        suite = Some(replacement);
                        suite_repaired = true;
                        local_test_repairs += 1;
                        pending = Some(Draft {
                            code: Some(code),
                            status: "OK".into(),
                            retryable: false,
                        });
                        failures.clear();
                        continue;
                    }
                }
                if verdict == "VERIFY_TEST_COMPILE_ERROR" {
                    if let Some(replacement) = verification::repair_generated_setup(current, &log) {
                        suite = Some(replacement);
                        local_test_repairs += 1;
                        suite_repaired = true;
                        pending = Some(Draft {
                            code: Some(code),
                            status: "OK".into(),
                            retryable: false,
                        });
                        failures.clear();
                        continue;
                    }
                    let correction_deadline =
                        deadline.and_then(|end| end.checked_sub(DELIVERY_RESERVE));
                    if let Some(error) = verification::independent_error(
                        prompt,
                        path,
                        current,
                        &log,
                        options.verify_timeout,
                        deadline,
                    ) {
                        generated_failures += 1;
                        if generated_failures < 2
                            && calls.len() < rounds
                            && correction_deadline.is_none_or(|end| Instant::now() < end)
                        {
                            suite_repaired = true;
                            let reply = verification::generate(
                                model,
                                prompt,
                                &refs,
                                correction_deadline,
                                timeout,
                                false,
                                Some((current, &error)),
                            )
                            .await;
                            calls.push(reply.call);
                            if let Some(replacement) = reply.suite {
                                suite = Some(replacement);
                                pending = Some(Draft {
                                    code: Some(code),
                                    status: "OK".into(),
                                    retryable: false,
                                });
                                failures.clear();
                                continue;
                            }
                            generated_failures += 1;
                        }
                        suite_status = "VERIFY_TEST_INVALID".into();
                        status = suite_status.clone();
                        if generated_failures >= 2 && reviews == 0 {
                            compile_only = true;
                            chosen = Some(code);
                            status = "GENERATED_TESTS_SKIPPED".into();
                        }
                        break;
                    }
                } else if calls.len() < rounds
                    && (reviews == 0 || (reviews == 1 && expectations == 1))
                {
                    reviews += 1;
                    messages = repair(&messages, &code, verdict, &log, true);
                    let audited = audit(
                        model,
                        &mut messages,
                        &code,
                        generated,
                        &log,
                        deadline.and_then(|end| end.checked_sub(DELIVERY_RESERVE)),
                        &mut calls,
                    )
                    .await;
                    let replacement = match audited {
                        Audit::Suite(mut suite) => {
                            expectations += 1;
                            suite_repaired = true;
                            suite.history.clone_from(&current.history);
                            Some(suite)
                        }
                        Audit::Candidate(answer)
                            if answer.code.is_none()
                                && validation_request_failed(&answer.status)
                                && has_time(deadline, Duration::from_secs(1)) =>
                        {
                            fallback_request_status = Some(answer.status);
                            chosen = Some(code);
                            break;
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
                                deadline.and_then(|end| end.checked_sub(DELIVERY_RESERVE)),
                                options.bounded().then_some(TEST_RETRY),
                                true,
                                None,
                            )
                            .await;
                            status = fresh.status().to_owned();
                            let request_status = fresh.call.status.clone();
                            calls.push(fresh.call);
                            if fresh.suite.is_none() {
                                if validation_request_failed(&request_status)
                                    && has_time(deadline, Duration::from_secs(1))
                                {
                                    fallback_request_status = Some(request_status);
                                    chosen = Some(code);
                                }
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
                            retryable: false,
                        });
                        failures.clear();
                        continue;
                    }
                }
            }
            if pending.is_none() {
                messages = repair(&messages, &code, verdict, &log, false);
            }
            failures.insert(code, (verdict, log));
        }
    }
    if fallback_request_status.is_some() {
        generated_failures += 1;
        compile_only = true;
        status = "GENERATED_TESTS_SKIPPED".into();
    }
    if calls.iter().any(|c| c.status == "TIMEOUT") {
        status = "TIMEOUT".into();
    } else if chosen.is_none() && checkpoint_allowed && tool_checkpoint.is_some() {
        let code = tool_checkpoint.take().unwrap();
        attempts.push(Attempt::new(
            "CHECK_OK",
            "tool_checkpoint",
            &code,
            String::new(),
        ));
        chosen = Some(code);
        compile_only = true;
        used_tool_checkpoint = true;
        status = "GENERATED_TESTS_SKIPPED".into();
    } else if chosen.is_none() && deadline.is_some_and(|time| Instant::now() >= time) {
        status = "SOLVE_TIMEOUT".into();
    }
    used_tool_checkpoint |= chosen
        .as_ref()
        .is_some_and(|code| tool_checkpoint.as_ref() == Some(code));
    let mut report = metrics(&calls);
    let variant = options
        .variant
        .to_possible_value()
        .unwrap()
        .get_name()
        .to_owned();
    let output_check = if chosen.is_some() && verify && !compile_only {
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
        "test_hedge_after":options.test_hedge_after,
        "candidate_idle_timeout":options.candidate_idle_timeout,
        "candidate_reasoning_timeout":options.candidate_reasoning_timeout,
        "test_hedge":test_restart.as_deref().filter(|reason| reason.starts_with("HEDGE_")),
        "local_repairs":attempts.iter().filter(|a| a.source=="rustc" && a.check=="CHECK_OK").count(),
        "transport_retries":{"verification":u8::from(test_transport),"candidate":u8::from(candidate_transport) + u8::from(retry_after_suite)},
        "attempt_restarts":{"verification":test_restart,"candidate":null},
        "tool_executions":tool_executions,"tool_protocol_fallback":tools_unsupported,
        "tool_markup_recovered":recovered_tool_markup,"local_test_repairs":local_test_repairs,
        "used_tool_checkpoint":used_tool_checkpoint,"retry_after_suite":retry_after_suite,
        "suite_repaired":suite_repaired,"suite_regenerated":suite_regenerated,
        "behavior_reviewed":reviews>0,"expectation_repairs":expectations,"reused_failures":reused,
        "rustdoc":docs,"config":model.config()
    }).as_object().unwrap().clone());
    if verify {
        if suite_status == "READY" {
            suite_status = "VERIFY_NOT_RUN".into();
        }
        report["verification"] = json!({"status":suite_status,"mode":if compile_only { "compile_only" } else { "behavior" },
            "generated_test_failures":generated_failures,"source":suite.as_ref().map_or("model", |s| s.source),
            "fallback_request_status":fallback_request_status,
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

    #[tokio::test]
    async fn normal_test_can_win_after_backup_started() {
        let primary = async {
            tokio::time::sleep(Duration::from_millis(20)).await;
            SuiteReply {
                suite: Suite::generated("#[test] fn example() { assert!(true); }".into()),
                call: Call {
                    status: "OK".into(),
                    ..Call::default()
                },
            }
        };
        tokio::pin!(primary);
        let backup = std::future::pending::<SuiteReply>();
        let (reply, history, reason) =
            race_test_requests(primary.as_mut(), backup, Instant::now()).await;
        assert!(reply.suite.is_some());
        assert_eq!(reason.as_deref(), Some("HEDGE_PRIMARY"));
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].status, "HEDGE_CANCELED");
    }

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

    #[test]
    fn tuple_expectations_can_change_without_changing_inputs() {
        let suite = "#[test]\nfn case() {\n    assert_eq!((r.x, r.y), (1.5, 2.0)); // 结果\n}\n";
        let diagnostic = "panicked at tests/harness_behavior.rs:4:5";
        let result =
            verification::correct_expectations(suite, r#"{"4":"(2.0, -4.0)"}"#, diagnostic, false)
                .unwrap();
        assert!(result
            .code
            .contains("assert_eq!((r.x, r.y), (2.0, -4.0)); // 结果"));
        let changed_input = suite
            .replace("r.x", "1.5")
            .replace("(1.5, 2.0)", "(2.0, -4.0)");
        assert!(
            verification::correct_expectations(suite, &changed_input, diagnostic, true).is_none()
        );
        assert!(verification::correct_expectations(
            suite,
            r#"{"4":"(r.x, r.y)"}"#,
            diagnostic,
            false
        )
        .is_none());
    }
}
