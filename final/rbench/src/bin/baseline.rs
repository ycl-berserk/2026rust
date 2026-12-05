//! baseline：让基线模型直出一次作答，并跑隐藏测试。
//!
//! ```text
//! set MIMO_API_KEY=...
//! cargo run --release --bin baseline -- ../gotcha/tasks/03-001-xxx
//! cargo run --release --bin baseline -- ../gotcha/tasks/03-001-xxx --runs 3
//! ```
//!
//! 每次都把作答写进 `ai/attempt-runN.rs`、结果写进 `ai/result-runN.txt`；
//! 最后一次同时覆盖 `ai/attempt.rs` / `ai/result.txt`（工具包约定的文件名）。

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use rbench::{ask_model, extract_rust_code, judge_task};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(task) = args.first() else {
        eprintln!("用法：baseline <题目目录> [--runs N] [--tag NAME]");
        return ExitCode::from(2);
    };
    let task_dir = PathBuf::from(task);
    let runs = parse_runs(&args).unwrap_or(1);
    let tag = parse_tag(&args);
    let suffix = tag
        .as_deref()
        .map(|value| format!("-{value}"))
        .unwrap_or_default();

    let prompt_path = task_dir.join("prompt.md");
    let prompt = match fs::read_to_string(&prompt_path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("读不到 {}：{err}", prompt_path.display());
            return ExitCode::from(2);
        }
    };
    let ai_dir = task_dir.join("ai");
    if let Err(err) = fs::create_dir_all(&ai_dir) {
        eprintln!("创建 {} 失败：{err}", ai_dir.display());
        return ExitCode::from(2);
    }

    let mut summary: Vec<(usize, String)> = Vec::new();
    let mut last_code = String::new();
    let mut last_output = String::new();

    for run in 1..=runs {
        println!("[run {run}/{runs}] 调用模型……");
        let reply = match ask_model(&prompt) {
            Ok(text) => text,
            Err(err) => {
                eprintln!("调用失败：{err}");
                let verdict = if err.starts_with("TIMEOUT") {
                    "TIMEOUT"
                } else {
                    "API_ERROR"
                };
                summary.push((run, verdict.to_string()));
                continue;
            }
        };
        let code = extract_rust_code(&reply);
        last_code = code.clone();

        let attempt_path = ai_dir.join(format!("attempt{suffix}-run{run}.rs"));
        let _ = fs::write(&attempt_path, &code);
        let _ = fs::write(ai_dir.join(format!("attempt{suffix}.rs")), &code);

        let candidate = ai_dir.join(".candidate.rs");
        let _ = fs::write(&candidate, &code);
        let outcome = match judge_task(&task_dir, &candidate) {
            Ok(outcome) => outcome,
            Err(err) => {
                eprintln!("判题失败：{err}");
                summary.push((run, "JUDGE_ERROR".to_string()));
                let _ = fs::remove_file(&candidate);
                continue;
            }
        };
        let _ = fs::remove_file(&candidate);

        let verdict = outcome.verdict.as_str().to_string();
        last_output = outcome.output.clone();
        println!("[run {run}/{runs}] {}", verdict);
        let report = format!(
            "task: {}\nrun: {run}\nmodel: {}\n\n== 判定：{} ==\n\n{}\n",
            task_dir.file_name().unwrap_or_default().to_string_lossy(),
            std::env::var("MIMO_MODEL").unwrap_or_else(|_| rbench::DEFAULT_MODEL.to_string()),
            verdict,
            outcome.output
        );
        let _ = fs::write(ai_dir.join(format!("result{suffix}-run{run}.txt")), &report);
        summary.push((run, verdict));
    }

    let mut text = String::new();
    text.push_str(&format!(
        "task: {}\nmodel: {}\ntemperature: 1\nthinking: enabled\nruns: {runs}\n\n",
        task_dir.file_name().unwrap_or_default().to_string_lossy(),
        std::env::var("MIMO_MODEL").unwrap_or_else(|_| rbench::DEFAULT_MODEL.to_string()),
    ));
    for (run, verdict) in &summary {
        text.push_str(&format!("run {run}: {verdict}\n"));
    }
    text.push('\n');
    if !last_code.is_empty() {
        text.push_str(&format!(
            "===== 最后一次作答（ai/attempt{suffix}.rs）=====\n"
        ));
    }
    if !last_output.is_empty() {
        text.push_str("\n===== 最后一次判题输出 =====\n");
        text.push_str(&last_output);
    }
    fs::write(ai_dir.join(format!("result{suffix}.txt")), text).ok();
    if !last_code.is_empty() {
        fs::write(ai_dir.join(format!("attempt{suffix}.rs")), last_code).ok();
    }

    let failed = summary
        .iter()
        .filter(|(_, v)| matches!(v.as_str(), "COMPILE_ERROR" | "TEST_FAIL" | "TIMEOUT"))
        .count();
    let api_errors = summary.iter().filter(|(_, v)| v == "API_ERROR").count();
    println!("\n汇总：{failed}/{runs} 次有效翻车（COMPILE_ERROR / TEST_FAIL / TIMEOUT）");
    if api_errors > 0 {
        eprintln!("注意：有 {api_errors} 次 API 调用失败，不计入翻车，请检查网关/key。");
    }
    if failed == 0 {
        eprintln!("警告：这道题基线一次都没翻车，按 A 的标准不算有效题。");
    }
    ExitCode::SUCCESS
}

fn parse_runs(args: &[String]) -> Option<usize> {
    let pos = args.iter().position(|a| a == "--runs")?;
    args.get(pos + 1)?.parse().ok()
}

fn parse_tag(args: &[String]) -> Option<String> {
    let pos = args.iter().position(|a| a == "--tag")?;
    let value = args.get(pos + 1)?.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}
