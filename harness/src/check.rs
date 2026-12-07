use std::{
    fs, io,
    path::Path,
    sync::LazyLock,
    time::{Duration, Instant},
};

use regex::Regex;
use serde::Serialize;
use serde_json::Value;

use crate::process;

static TOML: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?ms)^```toml[ \t]*\r?\n(.*?)^```[ \t]*\r?$").unwrap());
static PIN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^=\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.+-]+)?$").unwrap());

#[derive(Serialize)]
pub struct Attempt {
    pub check: &'static str,
    pub source: &'static str,
    #[serde(skip)]
    pub code: String,
    #[serde(skip)]
    pub diagnostic: String,
}

impl Attempt {
    pub fn new(check: &'static str, source: &'static str, code: &str, diagnostic: String) -> Self {
        Self {
            check,
            source,
            code: code.to_owned(),
            diagnostic,
        }
    }
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
pub struct Edit(usize, usize, String);

pub fn limit(seconds: u64, deadline: Option<Instant>) -> Duration {
    let allowed = Duration::from_secs(seconds);
    deadline.map_or(allowed, |end| {
        allowed.min(end.saturating_duration_since(Instant::now()))
    })
}

pub fn manifest(prompt: &str) -> Result<String, String> {
    let mut dependencies = std::collections::BTreeMap::new();
    for block in TOML.captures_iter(prompt) {
        let table: toml::Table = block[1]
            .parse()
            .map_err(|_| "Invalid TOML in problem statement")?;
        if let Some(value) = table.get("dependencies") {
            let entries = value
                .as_table()
                .ok_or("Expected a TOML dependencies table")?;
            for (name, version) in entries {
                if name.is_empty()
                    || !name
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                {
                    return Err("Invalid public dependency name".into());
                }
                let version = version
                    .as_str()
                    .filter(|v| PIN.is_match(v))
                    .ok_or("Use exact versions such as crate_name = \"=1.2.3\"")?;
                if dependencies
                    .insert(name.to_owned(), version.to_owned())
                    .is_some_and(|previous| previous != version)
                {
                    return Err(format!("Conflicting versions for {name}"));
                }
            }
        }
    }
    let mut result = "[package]\nname = \"task\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n[dependencies]\n".to_owned();
    for (name, spec) in dependencies {
        result.push_str(&format!("{name} = \"{spec}\"\n"));
    }
    Ok(result)
}

pub fn compiler_output(log: &str) -> (String, bool, Vec<Edit>) {
    let mut diagnostic = String::new();
    let mut errors = false;
    let mut edits = Vec::new();
    for line in log.lines() {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            diagnostic.push_str(line);
            diagnostic.push('\n');
            continue;
        };
        if value["reason"] != "compiler-message" {
            continue;
        }
        let message = &value["message"];
        if let Some(rendered) = message["rendered"]
            .as_str()
            .or_else(|| message["message"].as_str())
        {
            diagnostic.push_str(rendered);
            if !rendered.ends_with('\n') {
                diagnostic.push('\n');
            }
        }
        if message["level"] != "error" {
            continue;
        }
        errors = true;
        let children = message["children"].as_array().into_iter().flatten();
        for entry in std::iter::once(message).chain(children) {
            let replacements: Vec<_> = entry["spans"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|span| span["suggested_replacement"].is_string())
                .collect();
            let group: Option<Vec<_>> = replacements
                .into_iter()
                .map(|span| {
                    if span["suggestion_applicability"] != "MachineApplicable"
                        || !span["expansion"].is_null()
                        || span["file_name"].as_str()?.replace('\\', "/") != "src/lib.rs"
                    {
                        return None;
                    }
                    Some(Edit(
                        span["byte_start"].as_u64()?.try_into().ok()?,
                        span["byte_end"].as_u64()?.try_into().ok()?,
                        span["suggested_replacement"].as_str()?.to_owned(),
                    ))
                })
                .collect();
            if let Some(group) = group {
                edits.extend(group);
            }
        }
    }
    (diagnostic, errors, edits)
}

pub fn compact_log(text: &str) -> String {
    let chars: Vec<_> = text.chars().collect();
    if chars.len() <= 7_000 {
        return text.to_owned();
    }
    let first: String = chars[..5_000].iter().collect();
    let last: String = chars[chars.len() - 2_000..].iter().collect();
    format!("{first}\n[output truncated]\n{last}")
}

pub fn apply_edits(source: &str, mut edits: Vec<Edit>) -> Option<String> {
    edits.sort_unstable();
    edits.dedup();
    let mut last_start = None;
    let mut cursor = 0;
    let mut result = String::with_capacity(source.len());
    for Edit(start, end, replacement) in edits {
        if last_start == Some(start)
            || cursor > start
            || start > end
            || !source.is_char_boundary(start)
            || !source.is_char_boundary(end)
        {
            return None;
        }
        result.push_str(&source[cursor..start]);
        result.push_str(&replacement);
        cursor = end;
        last_start = Some(start);
    }
    result.push_str(&source[cursor..]);
    (result != source).then_some(result)
}

pub struct Checked {
    pub code: String,
    pub status: &'static str,
    pub diagnostic: String,
    pub attempts: Vec<Attempt>,
}

fn check_once(
    code: &str,
    work: &Path,
    timeout: Duration,
) -> io::Result<(&'static str, String, Vec<Edit>)> {
    fs::write(work.join("src/lib.rs"), code)?;
    let output = process::run(
        process::tool("CARGO")
            .args(["check", "--offline", "--lib", "--message-format=json"])
            .current_dir(work),
        timeout,
        2_000_000,
    )?;
    let (diagnostic, failed, edits) = compiler_output(&output.log);
    let status = match output.status {
        None => "CHECK_TIMEOUT",
        Some(status) if status.success() => "CHECK_OK",
        Some(_) if failed || diagnostic.contains("could not compile `task`") => "COMPILE_ERROR",
        Some(_) => "CHECK_ERROR",
    };
    Ok((status, compact_log(&diagnostic), edits))
}

pub fn check(code: String, work: &Path, timeout: u64, deadline: Option<Instant>) -> Checked {
    let (status, diagnostic, edits) = check_once(&code, work, limit(timeout, deadline))
        .unwrap_or_else(|error| ("CHECK_ERROR", error.to_string(), Vec::new()));
    let mut attempts = vec![Attempt::new(status, "model", &code, diagnostic.clone())];
    if status == "COMPILE_ERROR" {
        if let Some(patched) = apply_edits(&code, edits) {
            let (patched_status, log, _) = check_once(&patched, work, limit(timeout, deadline))
                .unwrap_or_else(|error| ("CHECK_ERROR", error.to_string(), Vec::new()));
            attempts.push(Attempt::new(patched_status, "rustc", &patched, log.clone()));
            if patched_status == "CHECK_OK" {
                return Checked {
                    code: patched,
                    status: patched_status,
                    diagnostic: log,
                    attempts,
                };
            }
        }
    }
    Checked {
        code,
        status,
        diagnostic,
        attempts,
    }
}
