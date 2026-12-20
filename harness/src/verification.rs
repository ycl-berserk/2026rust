use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    ops::Range,
    path::{Path, PathBuf},
    sync::LazyLock,
    time::Instant,
};

use quote::quote;
use regex::Regex;
use serde::Serialize;
use serde_json::{from_str, Value};
use sha2::{Digest, Sha256};
use syn::visit::{self, Visit};
use syn::{
    parse::{discouraged::Speculative, Parse, ParseStream},
    punctuated::Punctuated,
    spanned::Spanned,
    Expr, Item, Stmt, Token, Visibility,
};

use crate::{
    check::{compact_log, compiler_output, limit},
    model::{message, Call, Message, Model},
    process,
};

static PUBLIC_TEST: LazyLock<Regex> = LazyLock::new(|| fenced("rust,public-test|rust-test"));
static PUBLIC_API: LazyLock<Regex> = LazyLock::new(|| fenced("rust|rs"));
static INLINE_PUBLIC_FN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"`(pub fn [^`\r\n]+)`").unwrap());
static SCRATCH_BINDING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?m)^(\s*let\s+(?:mut\s+)?(\w+)\s*=\s*(?:harness_fixture::)?Scratch::new\(\))([ \t]*;)",
    )
    .unwrap()
});
static TEST_SUMMARY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;")
        .unwrap()
});
static FAILED_ASSERTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"panicked at tests[/\\]harness_behavior\.rs:(\d+):\d+").unwrap());
static ASSERTION_VALUES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*left: ([^\r\n]*)\r?\n\s*right: ([^\r\n]*)").unwrap());
static TEST_COMPILE_ERROR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^error\[(E\d+)\]: (.+)\n\s*--> tests[/\\]harness_behavior\.rs:(\d+):(\d+)")
        .unwrap()
});

const TEST_SYSTEM: &str = concat!(
    "你是独立的 Rust 验证工程师。直接输出一到两个可运行的 Cargo #[test]，只输出 Rust 源码。",
    "这是独立的 Cargo 集成测试，通过 task:: 调用公开接口（例如 use task::Foo;），直接验证各分支。",
    "不推演实现，不测试未声明的行为或平台差异。不使用网络、外部命令、unsafe 或忽略测试。",
    "并发测试使用有界等待；持有 RwLock 守卫且有写者等待时，不再次阻塞获取同一把锁。",
    "先释放会阻挡后台线程的守卫，再等待线程结束。"
);
const FIXTURE_HINT: &str = concat!(
    "同文件已提供临时文件辅助工具。用 let scratch = harness_fixture::Scratch::new().unwrap(); ",
    "再用 let file = scratch.open(\"name\").unwrap();，两个方法都返回 io::Result。",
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

#[derive(Default)]
struct PublicApi {
    names: BTreeSet<String>,
    methods: BTreeSet<(String, String)>,
    stub: String,
    declarations: usize,
}

impl Parse for PublicApi {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut api = Self::default();
        while !input.is_empty() {
            if input.peek(Token![impl]) {
                input.parse::<Token![impl]>()?;
                let receiver: syn::TypePath = input.parse()?;
                let name = receiver
                    .path
                    .segments
                    .last()
                    .ok_or_else(|| input.error("expected inherent type"))?
                    .ident
                    .to_string();
                let body;
                syn::braced!(body in input);
                let mut stub_methods = Vec::new();
                while !body.is_empty() {
                    let method: syn::ForeignItemFn = body.parse()?;
                    if !matches!(method.vis, Visibility::Public(_)) {
                        return Err(body.error("expected a public method declaration"));
                    }
                    let syn::ForeignItemFn { attrs, sig, .. } = method;
                    api.methods.insert((name.clone(), sig.ident.to_string()));
                    stub_methods.push(quote!(#(#attrs)* pub #sig { unimplemented!() }));
                }
                api.stub
                    .push_str(&quote!(impl #receiver { #(#stub_methods)* }).to_string());
                api.stub.push('\n');
                continue;
            }
            let ahead = input.fork();
            if let Ok(syn::ForeignItemFn {
                vis: Visibility::Public(_),
                attrs,
                sig,
                ..
            }) = ahead.parse()
            {
                input.advance_to(&ahead);
                api.declarations += 1;
                api.names.insert(sig.ident.to_string());
                api.stub
                    .push_str(&quote!(#(#attrs)* pub #sig { unimplemented!() }).to_string());
                api.stub.push('\n');
                continue;
            }
            let item: Item = input.parse()?;
            match &item {
                Item::Struct(item) if matches!(item.vis, Visibility::Public(_)) => {
                    api.names.insert(item.ident.to_string());
                }
                Item::Enum(item) if matches!(item.vis, Visibility::Public(_)) => {
                    api.names.insert(item.ident.to_string());
                }
                Item::Use(_) | Item::Type(_) => {}
                _ => return Err(input.error("expected public API declarations")),
            }
            api.stub.push_str(&quote!(#item).to_string());
            api.stub.push('\n');
        }
        Ok(api)
    }
}

fn public_api(prompt: &str) -> Option<PublicApi> {
    let fenced = PUBLIC_API.captures_iter(prompt).find_map(|cap| {
        let api = syn::parse_str::<PublicApi>(&cap[1]).ok()?;
        (api.declarations > 0 || !api.names.is_empty()).then_some(api)
    });
    fenced.or_else(|| {
        let declarations = INLINE_PUBLIC_FN
            .captures_iter(prompt)
            .map(|cap| format!("{};", cap[1].trim_end_matches(';')))
            .collect::<Vec<_>>()
            .join("\n");
        let api = syn::parse_str::<PublicApi>(&declarations).ok()?;
        (api.declarations > 0).then_some(api)
    })
}

pub fn complete_candidate(prompt: &str, source: &str) -> bool {
    let Some(api) = public_api(prompt) else {
        return false;
    };
    let Ok(file) = syn::parse_file(source) else {
        return false;
    };
    struct Placeholder(bool);
    impl<'ast> Visit<'ast> for Placeholder {
        fn visit_macro(&mut self, invocation: &'ast syn::Macro) {
            self.0 |= invocation
                .path
                .segments
                .last()
                .is_some_and(|name| name.ident == "todo" || name.ident == "unimplemented");
        }
    }
    let mut placeholder = Placeholder(false);
    placeholder.visit_file(&file);
    let names: BTreeSet<_> = file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Fn(item) if matches!(item.vis, Visibility::Public(_)) => {
                Some(item.sig.ident.to_string())
            }
            Item::Struct(item) if matches!(item.vis, Visibility::Public(_)) => {
                Some(item.ident.to_string())
            }
            Item::Enum(item) if matches!(item.vis, Visibility::Public(_)) => {
                Some(item.ident.to_string())
            }
            _ => None,
        })
        .collect();
    let methods: BTreeSet<_> = file
        .items
        .iter()
        .filter_map(|item| {
            let Item::Impl(item) = item else {
                return None;
            };
            let syn::Type::Path(receiver) = item.self_ty.as_ref() else {
                return None;
            };
            if item.trait_.is_some() {
                return None;
            }
            let name = receiver.path.segments.last()?.ident.to_string();
            Some(item.items.iter().filter_map(move |method| match method {
                syn::ImplItem::Fn(method) if matches!(method.vis, Visibility::Public(_)) => {
                    Some((name.clone(), method.sig.ident.to_string()))
                }
                _ => None,
            }))
        })
        .flatten()
        .collect();
    !placeholder.0 && api.names.is_subset(&names) && api.methods.is_subset(&methods)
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
    api: BTreeSet<String>,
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
        if let Ok(expressions) =
            invocation.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)
        {
            for expression in &expressions {
                self.visit_expr(expression);
            }
        }
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let mut names = path.segments.iter();
        if names.next().is_some_and(|segment| segment.ident == "task") {
            if let Some(segment) = names.next() {
                self.api.insert(segment.ident.to_string());
            }
        }
        visit::visit_path(self, path);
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
    let api = public_api(prompt);
    let combined = api.as_ref().is_some_and(|api| api.names.len() > 1);
    if let Some(api) = api.as_ref().filter(|_| combined) {
        let names = api
            .names
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("、");
        system.push_str(&format!("\n组合题必须覆盖每个公开入口：{names}。用完整 task:: 路径调用，验证每个入口的返回值，并按题意检查失败分支与元组所有字段。"));
    }
    if ["File", "RwLock", "Mutex", "文件", "中毒"]
        .iter()
        .any(|word| prompt.contains(word))
    {
        system.push('\n');
        system.push_str(FIXTURE_HINT);
    }
    if retry && !combined {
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
    let code = crate::extract_code(reply.text());
    let mut suite = Suite::generated(code).filter(|suite| {
        !combined
            || syn::parse_file(suite.generated.as_deref().unwrap_or_default()).is_ok_and(|file| {
                let mut signals = TestSignals::default();
                signals.visit_file(&file);
                api.as_ref()
                    .is_some_and(|api| api.names.is_subset(&signals.api))
            })
    });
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

pub fn execution_hung(log: &str) -> bool {
    // With one test thread, libtest prints this prefix before executing the test.
    log.lines()
        .last()
        .is_some_and(|line| line.starts_with("test ") && line.trim_end().ends_with(" ..."))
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
    let stub = public_api(prompt)?.stub;
    let probe = work.join("public-api");
    fs::create_dir_all(probe.join("src")).ok()?;
    fs::copy(work.join("Cargo.toml"), probe.join("Cargo.toml")).ok()?;
    fs::write(probe.join("src/lib.rs"), stub).ok()?;
    let (_, log, _) = run_inner(&probe, suite, timeout, deadline, false).ok()?;
    let reproduced: Vec<_> = TEST_COMPILE_ERROR
        .captures_iter(&log)
        .map(|cap| cap.extract::<4>().1)
        .collect();
    original
        .iter()
        .all(|error| reproduced.contains(error))
        .then_some(log)
}

pub fn repair_fixture_assertion(
    work: &Path,
    suite: &Suite,
    diagnostic: &str,
    deadline: Option<Instant>,
) -> Option<Suite> {
    let source = suite.generated.as_ref()?;
    let mut failures = FAILED_ASSERTION.captures_iter(diagnostic);
    let index = failures.next()?[1].parse::<usize>().ok()?.checked_sub(2)?;
    if failures.next().is_some() {
        return None;
    }
    let original_values = ASSERTION_VALUES.captures(diagnostic)?.extract::<2>().1;
    let mut lines: Vec<_> = source.lines().collect();
    expected_range(lines.get(index)?)?;
    let file = syn::parse_file(source).ok()?;
    let mut setup = Vec::new();
    let mut assertion = None;
    for item in &file.items {
        let Item::Fn(test) = item else { continue };
        if !test.attrs.iter().any(|attr| attr.path().is_ident("test")) {
            continue;
        }
        let statements = &test.block.stmts;
        let Some(position) = statements
            .iter()
            .position(|stmt| stmt.span().start().line == index + 1)
        else {
            continue;
        };
        let Stmt::Macro(statement) = &statements[position] else {
            return None;
        };
        let args = statement
            .mac
            .parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)
            .ok()?;
        assertion = Some((args[0].clone(), args[1].clone()));
        for stmt in &statements[..position] {
            match stmt {
                Stmt::Local(binding) => setup.push(binding),
                stmt if assertion_statement(stmt) => {}
                Stmt::Expr(Expr::ForLoop(loop_), _)
                    if loop_.body.stmts.iter().all(assertion_statement) => {}
                _ => return None,
            }
        }
        break;
    }
    let (left, right) = assertion?;
    let helpers = file.items.iter().filter(|item| match item {
        Item::Use(import) => matches!(&import.tree, syn::UseTree::Path(path)
            if matches!(path.ident.to_string().as_str(), "std" | "core")),
        Item::Fn(function) => !function
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident("test")),
        _ => false,
    });
    let probe = Suite::generated(
        quote! {
            #(#helpers)*
            #[test]
            fn harness_fixture_probe() {
                #(#setup)*
                assert_eq!(#left, #right, "harness fixture assertion replay");
            }
        }
        .to_string(),
    )?;
    // An empty task library ensures the replay cannot depend on the candidate.
    let directory = tempfile::tempdir_in(work).ok()?;
    let path = directory.path();
    fs::create_dir(path.join("src")).ok()?;
    fs::copy(work.join("Cargo.toml"), path.join("Cargo.toml")).ok()?;
    fs::write(path.join("src/lib.rs"), "").ok()?;
    let (verdict, log, _) = run_inner(path, &probe, 5, deadline, true).ok()?;
    if verdict != "VERIFY_TEST_FAIL"
        || !log.contains("assertion `left == right` failed: harness fixture assertion replay")
        || ASSERTION_VALUES.captures(&log)?.extract::<2>().1 != original_values
    {
        return None;
    }
    lines[index] = "";
    let mut replacement = Suite::generated(lines.join("\n"))?;
    replacement.history.clone_from(&suite.history);
    Some(replacement)
}

fn assertion_statement(stmt: &Stmt) -> bool {
    matches!(stmt, Stmt::Macro(statement)
        if ["assert", "assert_eq", "assert_ne"].iter().any(|name| statement.mac.path.is_ident(name)))
}

pub fn repair_generated_setup(suite: &Suite, diagnostic: &str) -> Option<Suite> {
    let source = suite.generated.as_ref()?;
    let mut lines: Vec<_> = source.lines().map(str::to_owned).collect();
    let mut fixed_import = false;
    for cap in TEST_COMPILE_ERROR.captures_iter(diagnostic) {
        let [id, message, row, _] = cap.extract::<4>().1;
        if id != "E0432" || !message.starts_with("unresolved import `crate::task`") {
            continue;
        }
        let Some(line) = row
            .parse::<usize>()
            .ok()
            .and_then(|row| row.checked_sub(2))
            .and_then(|index| lines.get_mut(index))
        else {
            continue;
        };
        if line.trim_start().starts_with("use crate::task::") {
            *line = line.replacen("use crate::task::", "use task::", 1);
            fixed_import = true;
        }
    }
    let code = if fixed_import {
        lines.join("\n") + "\n"
    } else {
        repair_fixture(source, diagnostic)?
    };
    let mut fixed = Suite::generated(code)?;
    fixed.history.clone_from(&suite.history);
    Some(fixed)
}

fn repair_fixture(source: &str, diagnostic: &str) -> Option<String> {
    if !diagnostic.contains("Result<Scratch,") {
        return None;
    }
    let lines: Vec<_> = source.lines().collect();
    let affected: Vec<_> = TEST_COMPILE_ERROR
        .captures_iter(diagnostic)
        .filter_map(|cap| {
            let [id, message, row, _] = cap.extract::<4>().1;
            if id != "E0599" || !message.contains("Result<") {
                return None;
            }
            let method = ["open", "path"]
                .into_iter()
                .find(|name| message.contains(&format!("`{name}`")))?;
            let line = lines.get(row.parse::<usize>().ok()?.checked_sub(2)?)?;
            Some((*line, method))
        })
        .collect();
    if affected.is_empty() {
        return None;
    }
    let code = SCRATCH_BINDING.replace_all(source, |cap: &regex::Captures<'_>| {
        if affected
            .iter()
            .any(|(line, method)| line.contains(&format!("{}.{method}(", &cap[2])))
        {
            format!(
                "{}.expect(\"create scratch directory\"){}",
                &cap[1], &cap[3]
            )
        } else {
            cap[0].to_owned()
        }
    });
    (code != source).then(|| code.into_owned())
}

pub fn correct_expectations(
    original: &str,
    payload: &str,
    diagnostic: &str,
    full_suite: bool,
) -> Option<Suite> {
    let failing: BTreeSet<_> = FAILED_ASSERTION
        .captures_iter(diagnostic)
        .filter_map(|cap| cap[1].parse::<usize>().ok()?.checked_sub(1))
        .collect();
    let ranges = assertion_expectations(original, &failing)?;
    let payload = payload.trim_matches('\n');
    let updates: BTreeMap<usize, String> = if full_suite {
        assertion_expectations(payload, &failing)?
            .into_iter()
            .map(|(line, range)| Some((line + 1, payload.get(range)?.to_owned())))
            .collect::<Option<_>>()?
    } else {
        serde_json::from_str(payload).ok()?
    };
    let mut code = original.to_owned();
    for (line, replacement) in updates.into_iter().rev() {
        let range = ranges.get(&line.checked_sub(1)?)?.clone();
        let replacement = replacement.trim();
        let old: Expr = syn::parse_str(original.get(range.clone())?).ok()?;
        let new: Expr = syn::parse_str(replacement).ok()?;
        if new.span().byte_range() != (0..replacement.len())
            || !same_expectation_structure(&old, &new)
        {
            return None;
        }
        code.replace_range(range, replacement);
    }
    if code == original || (full_suite && code.trim_matches('\n') != payload) {
        return None;
    }
    Suite::generated(code)
}

fn assertion_expectations(
    source: &str,
    failing: &BTreeSet<usize>,
) -> Option<BTreeMap<usize, Range<usize>>> {
    struct Expectations<'a> {
        failing: &'a BTreeSet<usize>,
        ranges: BTreeMap<usize, Range<usize>>,
        ambiguous: BTreeSet<usize>,
    }

    impl<'ast> Visit<'ast> for Expectations<'_> {
        fn visit_stmt_macro(&mut self, statement: &'ast syn::StmtMacro) {
            let line = statement.span().start().line;
            if !self.failing.contains(&line)
                || !statement.mac.path.is_ident("assert_eq")
                || !statement.attrs.is_empty()
            {
                return;
            }
            if let Ok(args) = statement
                .mac
                .parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)
            {
                if args.len() == 2
                    && self
                        .ranges
                        .insert(line, args[1].span().byte_range())
                        .is_some()
                {
                    self.ambiguous.insert(line);
                }
            }
        }
    }

    let file = syn::parse_file(source).ok()?;
    let mut found = Expectations {
        failing,
        ranges: BTreeMap::new(),
        ambiguous: BTreeSet::new(),
    };
    found.visit_file(&file);
    found
        .ranges
        .retain(|line, _| !found.ambiguous.contains(line));
    Some(found.ranges)
}

fn same_expectation_structure(old: &Expr, new: &Expr) -> bool {
    if literal_expectation(old) && literal_expectation(new) {
        return true;
    }
    fn same_elements(old: &Punctuated<Expr, Token![,]>, new: &Punctuated<Expr, Token![,]>) -> bool {
        old.len() == new.len()
            && old
                .iter()
                .zip(new)
                .all(|(old, new)| same_expectation_structure(old, new))
    }
    match (old, new) {
        (Expr::Array(old), Expr::Array(new)) => same_elements(&old.elems, &new.elems),
        (Expr::Tuple(old), Expr::Tuple(new)) => same_elements(&old.elems, &new.elems),
        (Expr::Reference(old), Expr::Reference(new)) => {
            old.mutability.is_none()
                && new.mutability.is_none()
                && same_expectation_structure(&old.expr, &new.expr)
        }
        (Expr::Call(old), Expr::Call(new)) => {
            matches!((old.func.as_ref(), new.func.as_ref()),
                (Expr::Path(old), Expr::Path(new))
                    if old.qself.is_none() && new.qself.is_none()
                        && old.path.get_ident().is_some()
                        && old.path.get_ident() == new.path.get_ident())
                && same_elements(&old.args, &new.args)
        }
        _ => false,
    }
}

fn expected_range(line: &str) -> Option<std::ops::Range<usize>> {
    use syn::spanned::Spanned;
    let syn::Stmt::Macro(statement) = syn::parse_str(line).ok()? else {
        return None;
    };
    if !statement.mac.path.is_ident("assert_eq") || !statement.attrs.is_empty() {
        return None;
    }
    let args = statement
        .mac
        .parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)
        .ok()?;
    if args.len() != 2 || !literal_expectation(&args[1]) {
        return None;
    }
    let range = args[1].span().byte_range();
    line.get(range.clone())?;
    Some(range)
}

fn literal_expectation(expr: &Expr) -> bool {
    match expr {
        Expr::Lit(lit) => matches!(
            lit.lit,
            syn::Lit::Bool(_)
                | syn::Lit::Char(_)
                | syn::Lit::Float(_)
                | syn::Lit::Int(_)
                | syn::Lit::Str(_)
        ),
        Expr::Unary(unary) if matches!(unary.op, syn::UnOp::Neg(_)) => {
            matches!(unary.expr.as_ref(), Expr::Lit(lit) if matches!(lit.lit, syn::Lit::Int(_) | syn::Lit::Float(_)))
        }
        Expr::Tuple(tuple) => tuple.elems.iter().all(literal_expectation),
        Expr::Paren(paren) => literal_expectation(&paren.expr),
        Expr::Reference(reference) if reference.mutability.is_none() => {
            literal_expectation(&reference.expr)
        }
        Expr::Path(path) => path.qself.is_none() && path.path.is_ident("None"),
        Expr::Call(call) => {
            matches!(call.func.as_ref(), Expr::Path(path) if path.qself.is_none() && path.path.is_ident("Some"))
                && call.args.len() == 1
                && literal_expectation(&call.args[0])
        }
        _ => false,
    }
}
