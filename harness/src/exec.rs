use std::{fs, path::Path, time::Instant};

use serde::Deserialize;
use serde_json::json;

use crate::{
    check,
    model::ToolCall,
    verification::{self, Suite},
    Options,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Arguments {
    operation: Operation,
    source: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Operation {
    CargoCheck,
    CargoTest,
}

pub async fn run(
    call: &ToolCall,
    workspace: &Path,
    suite: Option<&Suite>,
    options: &Options,
    deadline: Option<Instant>,
) -> String {
    match execute(call, workspace, suite, options, deadline).await {
        Ok(response) => response,
        Err(error) => json!({"status":"EXEC_ERROR","diagnostic":error}).to_string(),
    }
}

async fn execute(
    call: &ToolCall,
    workspace: &Path,
    suite: Option<&Suite>,
    options: &Options,
    deadline: Option<Instant>,
) -> Result<String, String> {
    if call.kind != "function" || call.function.name != "exec" {
        return Err("Only the exec function is available".into());
    }
    let args: Arguments = serde_json::from_str(&call.function.arguments)
        .map_err(|_| "Expected operation (cargo_check or cargo_test) and complete source")?;
    if args.source.trim().is_empty() || args.source.len() > 256_000 {
        return Err("Expected nonempty Rust source up to 256 KB".into());
    }
    if matches!(args.operation, Operation::CargoTest) && suite.is_none() {
        return Err("No independent or task-provided tests are available. Use cargo_check or return the candidate.".into());
    }
    // Use a separate crate so requested tool operations cannot disturb the last verified candidate.
    let work = workspace.join("exec");
    fs::create_dir_all(work.join("src")).map_err(|e| e.to_string())?;
    fs::copy(workspace.join("Cargo.toml"), work.join("Cargo.toml")).map_err(|e| e.to_string())?;
    let original = args.source;
    let submitted = original.clone();
    let dir = work.clone();
    let check_timeout = options.check_timeout;
    let checked =
        tokio::task::spawn_blocking(move || check::check(submitted, &dir, check_timeout, deadline))
            .await
            .map_err(|_| "Cargo check worker failed")?;
    let patched = (checked.code != original).then_some(checked.code);
    if checked.status == "CHECK_OK" && matches!(args.operation, Operation::CargoTest) {
        let (status, log, counts) =
            verification::run(&work, suite.unwrap(), options.verify_timeout, deadline);
        return Ok(
            json!({"status":status,"diagnostic":log,"counts":counts,"cargo_fixed_source":patched})
                .to_string(),
        );
    }
    Ok(json!({"status":checked.status,"diagnostic":checked.diagnostic,"cargo_fixed_source":patched}).to_string())
}
