use std::{
    fs,
    path::{Path, PathBuf},
    sync::LazyLock,
    time::Instant,
};

use regex::Regex;
use serde::Serialize;
use serde_json::{from_str, Value};
use sha2::{Digest, Sha256};
use syn::visit::{self, Visit};

use crate::{
    check::{compact_log, compiler_output, limit},
    model::{message, Call, Message, Model},
    process,
};

static PUBLIC_TEST: LazyLock<Regex> = LazyLock::new(|| fenced("rust,public-test|rust-test"));
static PUBLIC_API: LazyLock<Regex> = LazyLock::new(|| fenced("rust|rs"));
static DECLARATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)^(?:use\s+[^;]+;|pub\s+(?:const\s+)?fn\s+[^{};]*;)").unwrap()
});
static TEST_SUMMARY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;")
        .unwrap()
});
static FAILED_ASSERTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"panicked at tests[/\\]harness_behavior\.rs:(\d+):\d+").unwrap());
static TEST_COMPILE_ERROR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^error\[(E\d+)\]: (.+)\n\s*--> tests[/\\]harness_behavior\.rs:(\d+):(\d+)")
        .unwrap()
});
const LITERAL: &str = r#"(?:true|false|None|[-+]?\d[\d_]*|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)')"#;
static EXPECTED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r"^(\s*assert_eq!\(.*?,\s*)((?:Some\(\s*&?\s*{LITERAL}\s*\)|&?\s*{LITERAL}))(\s*\);\s*(?://.*)?)$")).unwrap()
});

const TEST_SYSTEM: &str = concat!(
    "你是独立的 Rust 验证工程师。直接输出一到两个可运行的 Cargo #[test]，只输出 Rust 源码。",
    "每个测试用一个有确定语义的输入和一个具体断言，通过 task:: 调用公开接口。确认输入触发预期分支。",
    "不推演实现，不测试未声明的行为或平台差异。不使用网络、外部命令、unsafe 或忽略测试。"
);
const FIXTURE_HINT: &str = concat!(
    "同文件已提供 harness_fixture::Scratch::new() 和 scratch.open(\"name\")，返回 io::Result，",
    "open 可对同一文件获取独立读写句柄。将 Scratch 先声明，使文件句柄先释放。",
    "可用 harness_fixture::poison_write(&lock) 确定性地使 RwLock 中毒。"
);
const FIXTURE: &str = include_str!("test_fixture.rs");

pub fn fenced(language: &str) -> Regex {
    Regex::new(&format!(
        "(?ms)^```(?:{language})[ \\t]*\\r?\\n(.*?)^```[ \\t]*\\r?$"
    ))
    .unwrap()
}

pub struct Suite {
    pub source: &'static str,
    pub code: String,
    pub generated: Option<String>,
    pub history: Vec<Message>,
}

impl Suite {
    pub fn public(prompt: &str) -> Option<Self> {
        let code = PUBLIC_TEST
            .captures_iter(prompt)
            .enumerate()
            .map(|(index, cap)| format!("mod public_{} {{\n{}\n}}", index + 1, &cap[1]))
            .collect::<Vec<_>>()
            .join("\n");
        (!code.is_empty()).then_some(Self {
            source: "prompt",
            code,
            generated: None,
            history: Vec::new(),
        })
    }

    pub fn generated(code: String) -> Option<Self> {
        has_behavior_assertion(&code).then(|| Self {
            source: "model",
            code: format!("#![forbid(unsafe_code)]\n{code}\n{FIXTURE}"),
            generated: Some(code),
            history: Vec::new(),
        })
    }
}

#[derive(Default)]
struct TestSignals {
    test: bool,
    assertion: bool,
}

impl<'ast> Visit<'ast> for TestSignals {
    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        if function
            .attrs
            .iter()
            .any(|attribute| attribute.path().is_ident("test"))
        {
            self.test = true;
            self.assertion |= function
                .attrs
                .iter()
                .any(|attribute| attribute.path().is_ident("should_panic"));
        }
        visit::visit_item_fn(self, function);
    }

    fn visit_macro(&mut self, invocation: &'ast syn::Macro) {
        self.assertion |= invocation.path.segments.last().is_some_and(|name| {
            matches!(
                name.ident.to_string().as_str(),
                "assert" | "assert_eq" | "assert_ne" | "panic"
            )
        });
        visit::visit_macro(self, invocation);
    }
}

fn has_behavior_assertion(source: &str) -> bool {
    let Ok(file) = syn::parse_file(source) else {
        return false;
    };
    let mut signals = TestSignals::default();
    signals.visit_file(&file);
    signals.test && signals.assertion
}

pub struct SuiteReply {
    pub suite: Option<Suite>,
    pub call: Call,
}

impl SuiteReply {
    pub fn status(&self) -> &str {
        if self.suite.is_some() {
            "READY"
        } else if self.call.status == "OK" || self.call.status == "API_ERROR" {
            "VERIFY_NO_SUITE"
        } else {
            &self.call.status
        }
    }
}

pub async fn generate(
    model: &Model,
    prompt: &str,
    references: &str,
    deadline: Option<Instant>,
    attempt: Option<u64>,
    retry: bool,
    correction: Option<(&Suite, &str)>,
) -> SuiteReply {
    let mut system = TEST_SYSTEM.to_owned();
    if ["File", "RwLock", "Mutex", "文件", "中毒"]
        .iter()
        .any(|word| prompt.contains(word))
    {
        system.push('\n');
        system.push_str(FIXTURE_HINT);
    }
    if retry {
        system.push_str("\n本轮只写一个确定性测试，用最少准备代码和一个断言。");
    }
    if !references.is_empty() {
        system.push_str("\n\n");
        system.push_str(references);
    }
    let mut messages = vec![message("system", system), message("user", prompt)];
    if let Some((previous, diagnostic)) = correction {
        if !previous.history.is_empty() {
            messages.clone_from(&previous.history);
        }
        let source = previous.generated.as_deref().unwrap_or(&previous.code);
        messages.push(message("user", format!("测试在题面的独立公开接口上也无法编译。只修正类型或语法，保持断言和覆盖场景。\n{diagnostic}\n当前测试：\n{source}")));
    }
    let (reply, mut call) = model.ask(&messages, deadline, attempt).await;
    let mut suite = Suite::generated(crate::extract_code(reply.text()));
    if let Some(suite) = &mut suite {
        messages.push(reply.assistant());
        suite.history = messages;
    } else if call.status == "OK" {
        call.status = "VERIFY_NO_SUITE".into();
    }
    SuiteReply { suite, call }
}

#[derive(Default, Serialize)]
pub struct Counts {
    passed: u64,
    failed: u64,
    ignored: u64,
}

pub fn run(
    work: &Path,
    suite: &Suite,
    timeout: u64,
    deadline: Option<Instant>,
) -> (&'static str, String, Counts) {
    match run_inner(work, suite, timeout, deadline, true) {
        Ok(result) => result,
        Err(error) => ("VERIFY_ERROR", error.to_string(), Counts::default()),
    }
}

fn run_inner(
    work: &Path,
    suite: &Suite,
    timeout: u64,
    deadline: Option<Instant>,
    execute: bool,
) -> std::io::Result<(&'static str, String, Counts)> {
    let no_cases = Counts::default;
    fs::create_dir_all(work.join("tests"))?;
    fs::write(work.join("tests/harness_behavior.rs"), &suite.code)?;
    let mut hash = Sha256::new();
    hash.update(fs::read(work.join("src/lib.rs"))?);
    hash.update([0]);
    hash.update(suite.code.as_bytes());
    let hash = format!("{:x}", hash.finalize());
    let target = work.join("target").join(&hash[..16]);
    let build = process::run(
        process::tool("CARGO")
            .args([
                "test",
                "--offline",
                "--no-run",
                "--test",
                "harness_behavior",
                "--config",
                "profile.test.incremental=false",
                "--message-format=json",
                "--target-dir",
            ])
            .arg(&target)
            .current_dir(work),
        limit(timeout, deadline),
        2_000_000,
    )?;
    match build.status {
        None => return Ok(("VERIFY_TIMEOUT", build.log, no_cases())),
        Some(status) if !status.success() => {
            let (diagnostic, error, _) = compiler_output(&build.log);
            let verdict = if error && !diagnostic.contains("error: linking with") {
                "VERIFY_TEST_COMPILE_ERROR"
            } else {
                "VERIFY_ERROR"
            };
            return Ok((verdict, compact_log(&diagnostic), no_cases()));
        }
        _ if !execute => return Ok(("VERIFY_COMPILES", String::new(), no_cases())),
        _ => {}
    }
    let target = target.canonicalize()?;
    let binary = build
        .log
        .lines()
        .filter_map(|line| from_str::<Value>(line).ok())
        .find_map(|value| {
            if value["reason"] != "compiler-artifact"
                || value["target"]["name"] != "harness_behavior"
            {
                return None;
            }
            let path = PathBuf::from(value["executable"].as_str()?)
                .canonicalize()
                .ok()?;
            (path.is_file() && path.starts_with(&target)).then_some(path)
        });
    let Some(binary) = binary else {
        return Ok((
            "VERIFY_ERROR",
            "Cargo did not report a test executable in the temporary directory.".into(),
            no_cases(),
        ));
    };
    let mut command = std::process::Command::new(binary);
    process::sanitize(&mut command);
    let test = process::run(
        command
            .args(["--test-threads=1", "--color", "never"])
            .current_dir(work),
        limit(timeout, deadline),
        7_000,
    )?;
    let Some(status) = test.status else {
        return Ok(("VERIFY_TIMEOUT", test.log, no_cases()));
    };
    let Some(fields) = TEST_SUMMARY.captures(&test.log) else {
        return Ok(("VERIFY_ERROR", test.log, no_cases()));
    };
    let counts = Counts {
        passed: fields[1].parse().unwrap_or(0),
        failed: fields[2].parse().unwrap_or(0),
        ignored: fields[3].parse().unwrap_or(0),
    };
    let verdict = if !status.success() || counts.failed > 0 {
        "VERIFY_TEST_FAIL"
    } else if counts.passed == 0 || counts.ignored > 0 {
        "VERIFY_NO_CASES"
    } else {
        "BEHAVIOR_TESTS_PASS"
    };
    Ok((verdict, test.log, counts))
}

pub fn independent_error(
    prompt: &str,
    work: &Path,
    suite: &Suite,
    diagnostic: &str,
    timeout: u64,
    deadline: Option<Instant>,
) -> Option<String> {
    let original: Vec<_> = TEST_COMPILE_ERROR
        .captures_iter(diagnostic)
        .map(|cap| cap.extract::<4>().1)
        .collect();
    if original.is_empty() {
        return None;
    }
    let stub = PUBLIC_API.captures_iter(prompt).find_map(|cap| {
        let mut rest = cap.get(1)?.as_str().trim();
        let mut stub = String::new();
        let mut function = false;
        while !rest.is_empty() {
            let declaration = DECLARATION.find(rest)?;
            let text = declaration.as_str();
            if text.starts_with("pub ") {
                function = true;
                stub.push_str(text.strip_suffix(';')?);
                stub.push_str(" { unimplemented!() }\n");
            } else {
                stub.push_str(text);
                stub.push('\n');
            }
            rest = rest[declaration.end()..].trim_start();
        }
        function.then_some(stub)
    })?;
    let probe = work.join("public-api");
    fs::create_dir_all(probe.join("src")).ok()?;
    fs::copy(work.join("Cargo.toml"), probe.join("Cargo.toml")).ok()?;
    fs::write(probe.join("src/lib.rs"), stub).ok()?;
    let (_, log, _) = run_inner(&probe, suite, timeout, deadline, false).ok()?;
    TEST_COMPILE_ERROR
        .captures_iter(&log)
        .any(|cap| original.contains(&cap.extract::<4>().1))
        .then_some(log)
}

pub fn correct_expectations(
    original: &str,
    payload: &str,
    diagnostic: &str,
    full_suite: bool,
) -> Option<Suite> {
    let mut lines: Vec<String> = original.lines().map(str::to_owned).collect();
    let failing: Vec<usize> = FAILED_ASSERTION
        .captures_iter(diagnostic)
        .filter_map(|cap| cap[1].parse::<usize>().ok()?.checked_sub(2))
        .collect();
    let updates: Vec<(usize, String)> = if full_suite {
        let replacement: Vec<_> = payload.trim_matches('\n').lines().collect();
        if replacement.len() != lines.len() {
            return None;
        }
        lines
            .iter()
            .zip(replacement)
            .enumerate()
            .filter(|(_, (old, new))| old.as_str() != *new)
            .map(|(index, (_, new))| (index, new.to_owned()))
            .collect()
    } else {
        let proposed: std::collections::BTreeMap<String, String> =
            serde_json::from_str(payload).ok()?;
        proposed
            .into_iter()
            .map(|(number, value)| {
                let index = number.parse::<usize>().ok()?.checked_sub(2)?;
                if value.contains(['\n', '\r']) {
                    return None;
                }
                let old = EXPECTED.captures(lines.get(index)?)?;
                Some((index, format!("{}{value}{}", &old[1], &old[3])))
            })
            .collect::<Option<_>>()?
    };
    if updates.is_empty() {
        return None;
    }
    let mut edited = false;
    for (index, new) in updates {
        if !failing.contains(&index) {
            return None;
        }
        let before = EXPECTED.captures(lines.get(index)?)?;
        let after = EXPECTED.captures(&new)?;
        if before[1] != after[1] || before[3] != after[3] {
            return None;
        }
        edited |= lines[index] != new;
        lines[index] = new;
    }
    if !edited {
        return None;
    }
    Suite::generated(format!("{}\n", lines.join("\n")))
}
