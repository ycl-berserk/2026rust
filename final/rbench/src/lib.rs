//! rbench：A/B 共用的判题与基线工具。
//!
//! - `judge`：把任意一份 `lib.rs` 放进题目的临时副本，只跑 `tests/` 下的隐藏测试。
//! - `baseline`：读 `prompt.md`，直出一次 `mimo-v2.6-pro`（temperature=1、thinking 开启），
//!   抠出代码块、跑隐藏测试，把作答与结果写进题目的 `ai/` 目录。
//!
//! 这个 crate 只依赖标准库 + reqwest/serde。

use serde::Serialize;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const DEFAULT_BASE_URL: &str = "http://207.166.164.86:80/v1";
pub const DEFAULT_MODEL: &str = "mimo-v2.6-pro";
pub const SYSTEM_PROMPT: &str = "你是 Rust 程序员，只输出 lib.rs";

/// 一次判题的结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    CompileError,
    TestFail,
    Timeout,
    NoTests,
}

impl Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Pass => "PASS",
            Verdict::CompileError => "COMPILE_ERROR",
            Verdict::TestFail => "TEST_FAIL",
            Verdict::Timeout => "TIMEOUT",
            Verdict::NoTests => "NO_TESTS",
        }
    }

    pub fn passed(self) -> bool {
        self == Verdict::Pass
    }
}

/// 判题输出。
pub struct Outcome {
    pub verdict: Verdict,
    pub output: String,
}

/// 把 `task_dir` 复制到临时目录，用 `candidate` 替换 `src/lib.rs`，只跑隐藏测试。
pub fn judge_task(task_dir: &Path, candidate: &Path) -> Result<Outcome, String> {
    let task_dir = task_dir
        .canonicalize()
        .map_err(|e| format!("题目目录不存在：{}（{e}）", task_dir.display()))?;
    let source = fs::read_to_string(candidate)
        .map_err(|e| format!("读不到候选文件 {}（{e}）", candidate.display()))?;
    if !task_dir.join("Cargo.toml").is_file() {
        return Err(format!("{} 下没有 Cargo.toml", task_dir.display()));
    }

    let work = temp_dir("judge");
    let result = judge_in(&task_dir, &source, &work);
    let _ = fs::remove_dir_all(&work);
    result
}

/// 直接在题目目录里判一份源码（内部用，调用方负责清理临时目录）。
pub fn judge_in(task_dir: &Path, source: &str, work: &Path) -> Result<Outcome, String> {
    copy_dir(task_dir, work).map_err(|e| format!("复制题目目录失败：{e}"))?;
    fs::write(work.join("src").join("lib.rs"), source)
        .map_err(|e| format!("写入临时 lib.rs 失败：{e}"))?;

    let (status, output) = run_cargo_test(work, Duration::from_secs(300))
        .map_err(|e| format!("启动 cargo test 失败：{e}"))?;
    let verdict = classify(status, &output);
    Ok(Outcome { verdict, output })
}

/// `tests/` 下每个 `.rs` 都是独立的测试 crate；只跑它们，不跑 AI 自己写在 lib.rs 里的单元测试。
fn hidden_test_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir.join("tests"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                return None;
            }
            path.file_stem().map(|s| s.to_string_lossy().to_string())
        })
        .collect();
    names.sort();
    names
}

/// 读题面并让基线模型直出一次作答。
pub fn ask_model(prompt: &str) -> Result<String, String> {
    let key = api_key()?;
    let base = std::env::var("MIMO_BASE_URL").unwrap_or_else(|_| DEFAULT_BASE_URL.to_string());
    let model = std::env::var("MIMO_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.to_string());

    let client = reqwest::blocking::Client::builder()
        // 网关在校内网，绕开系统代理，否则会被代理接走变成 502。
        .no_proxy()
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败：{e}"))?;

    let body = ChatRequest {
        model: &model,
        messages: vec![
            ChatMessage {
                role: "system",
                content: SYSTEM_PROMPT,
            },
            ChatMessage {
                role: "user",
                content: prompt,
            },
        ],
        temperature: 1.0,
        thinking: Thinking { kind: "enabled" },
        max_tokens: 8192,
    };

    let resp = client
        .post(format!("{}/chat/completions", base.trim_end_matches('/')))
        .bearer_auth(&key)
        .json(&body)
        .send()
        .map_err(network_hint)?;

    let status = resp.status();
    let text = resp.text().map_err(|e| format!("读取响应失败：{e}"))?;
    if !status.is_success() {
        return Err(format!("HTTP {status}：{}", truncate(&text, 800)));
    }
    let value: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| format!("响应不是 JSON：{e}\n{}", truncate(&text, 800)))?;
    let content = value["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("");
    if content.trim().is_empty() {
        return Err(format!("模型没有返回 content：{}", truncate(&text, 800)));
    }
    Ok(content.to_string())
}

/// 从模型回答里抠出第一段 Rust 代码块；没有代码块就整段当作代码。
pub fn extract_rust_code(text: &str) -> String {
    let mut blocks: Vec<(String, String)> = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("```") {
        let after = &rest[start + 3..];
        let Some(nl) = after.find('\n') else { break };
        let lang = after[..nl].trim().to_ascii_lowercase();
        let body = &after[nl + 1..];
        let Some(end) = body.find("```") else { break };
        blocks.push((lang, body[..end].to_string()));
        rest = &body[end + 3..];
    }

    if let Some((_, code)) = blocks
        .iter()
        .find(|(lang, _)| lang == "rust" || lang == "rs")
        .or_else(|| blocks.first())
    {
        return format!("{}\n", code.trim());
    }
    format!("{}\n", text.trim())
}

/// 根据 cargo 输出判断生 verdict。
pub fn classify(status: Option<ExitStatus>, output: &str) -> Verdict {
    if status.is_none() {
        return Verdict::Timeout;
    }
    let mut saw_result = false;
    let mut any_failed = false;
    for line in output.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("test result:") {
            saw_result = true;
            if rest.contains("FAILED") {
                any_failed = true;
            }
        }
    }
    if any_failed {
        return Verdict::TestFail;
    }
    if saw_result {
        return Verdict::Pass;
    }
    if output.contains("could not compile")
        || output.contains("error[E")
        || output.contains("error: expected")
        || output.contains("error: cannot")
        || output.contains("error: unresolved")
    {
        return Verdict::CompileError;
    }
    Verdict::NoTests
}

fn api_key() -> Result<String, String> {
    if let Ok(k) = std::env::var("MIMO_API_KEY") {
        let k = k.trim().to_string();
        if !k.is_empty() {
            return Ok(k);
        }
    }
    if let Ok(path) = std::env::var("MIMO_API_KEY_FILE") {
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("读不到 MIMO_API_KEY_FILE={path}（{e}）"))?;
        let key = text.lines().next().unwrap_or("").trim().to_string();
        if !key.is_empty() {
            return Ok(key);
        }
    }
    Err("没有 API key：请设置环境变量 MIMO_API_KEY（或 MIMO_API_KEY_FILE）".to_string())
}

fn network_hint(e: reqwest::Error) -> String {
    format!(
        "调用模型失败：{e}\n提示：网关 207.166.164.86 可能只在校内网可达；\
         确认已连校园网/VPN，且请求没有被系统代理劫持（本工具已 no_proxy）。"
    )
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &s[..end])
}

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!("rbench-{tag}-{}-{nanos}", std::process::id()))
}

fn copy_dir(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if matches!(name_str.as_ref(), "target" | "ai" | ".git") {
            continue;
        }
        let to = dst.join(&name);
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &to)?;
        } else {
            fs::copy(entry.path(), &to)?;
        }
    }
    Ok(())
}

fn run_cargo_test(dir: &Path, timeout: Duration) -> io::Result<(Option<ExitStatus>, String)> {
    let out_path = dir.join(".rbench-stdout.txt");
    let err_path = dir.join(".rbench-stderr.txt");
    let stdout = fs::File::create(&out_path)?;
    let stderr = fs::File::create(&err_path)?;

    let mut command = Command::new(cargo());
    let tests = hidden_test_names(dir);
    if tests.is_empty() {
        command.args(["test", "--tests"]);
    } else {
        command.arg("test");
        for name in &tests {
            command.arg("--test").arg(name);
        }
    }
    command.args(["--", "--test-threads=1"]);

    let mut child = command
        .current_dir(dir)
        .env("CARGO_TERM_COLOR", "never")
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr))
        .spawn()?;

    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            let text = read_outputs(&out_path, &err_path);
            return Ok((Some(status), text));
        }
        if start.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            let mut text = read_outputs(&out_path, &err_path);
            text.push_str("\n[已超时，进程被终止]\n");
            return Ok((None, text));
        }
        thread::sleep(Duration::from_millis(100));
    }
}

fn read_outputs(out_path: &Path, err_path: &Path) -> String {
    let mut text = fs::read_to_string(out_path).unwrap_or_default();
    text.push_str(&fs::read_to_string(err_path).unwrap_or_default());
    let _ = fs::remove_file(out_path);
    let _ = fs::remove_file(err_path);
    text
}

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<ChatMessage<'a>>,
    temperature: f64,
    thinking: Thinking,
    max_tokens: u32,
}

#[derive(Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Serialize)]
struct Thinking {
    #[serde(rename = "type")]
    kind: &'static str,
}
