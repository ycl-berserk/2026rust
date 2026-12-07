use std::{fs, path::PathBuf, process::ExitCode};

use clap::Parser;
use rust_harness::{model::Model, repository_root, solve, validate_output, Options};

#[derive(Parser)]
#[command(about = "Solve a Rust task using only its prompt")]
struct Args {
    prompt: PathBuf,
    output: PathBuf,
    #[command(flatten)]
    options: Options,
}

#[tokio::main(worker_threads = 2)]
async fn main() -> ExitCode {
    match run(Args::parse()).await {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

async fn run(args: Args) -> Result<bool, String> {
    validate_output(&args.output).map_err(|e| e.to_string())?;
    let prompt = if args.prompt.is_file() {
        args.prompt
    } else {
        repository_root().join(args.prompt)
    };
    let prompt = fs::read_to_string(prompt).map_err(|e| e.to_string())?;
    let model = Model::from_env()?;
    let mut solution = solve(&prompt, &model, &args.options).await?;
    solution.save(&args.output).map_err(|e| e.to_string())?;
    let delivered = solution.code.is_some();
    let status = if delivered {
        &solution.report["output_check"]
    } else {
        &solution.report["status"]
    };
    println!(
        "{} | requests={} | {}",
        status.as_str().unwrap_or("OUTPUT"),
        solution.report["requests"],
        args.output.display()
    );
    Ok(delivered)
}
