//! judge：给任意一份 lib.rs 判分。
//!
//! ```text
//! cargo run --release --bin judge -- ../gotcha/tasks/03-001-xxx ../gotcha/tasks/03-001-xxx/src/lib.rs
//! ```

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("用法：judge <题目目录> <候选 lib.rs>");
        return ExitCode::from(2);
    }

    let task = PathBuf::from(&args[0]);
    let candidate = PathBuf::from(&args[1]);

    match rbench::judge_task(&task, &candidate) {
        Ok(outcome) => {
            println!("== 判定：{} ==", outcome.verdict.as_str());
            println!("VERDICT: {}", outcome.verdict.as_str());
            print_output(&outcome.output);
            if outcome.verdict.passed() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(err) => {
            eprintln!("judge 出错：{err}");
            ExitCode::from(2)
        }
    }
}

fn print_output(output: &str) {
    let lines: Vec<&str> = output.lines().collect();
    // 编译错误时只打印报错附近；测试时打印最后的统计。
    if output.contains("error[E") || output.contains("could not compile") {
        for line in lines.iter().filter(|l| {
            l.contains("error")
                || l.contains("-->")
                || l.contains("note:")
                || l.contains("required by")
        }) {
            println!("{line}");
        }
        return;
    }
    let start = lines.len().saturating_sub(80);
    for line in &lines[start..] {
        println!("{line}");
    }
}
