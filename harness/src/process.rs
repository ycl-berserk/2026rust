use std::{
    env,
    io::{self, Read, Seek, SeekFrom},
    process::{Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};

pub struct Output {
    pub status: Option<ExitStatus>,
    pub log: String,
}

pub fn sanitize(command: &mut Command) {
    for (name, _) in env::vars_os() {
        let key = name.to_string_lossy().to_ascii_uppercase();
        if key.starts_with("MIMO_") || key == "HARNESS_CONFIG" {
            command.env_remove(name);
        }
    }
}

pub fn tool(name: &str) -> Command {
    let mut command = Command::new(env::var_os(name).unwrap_or_else(|| name.to_lowercase().into()));
    sanitize(&mut command);
    command
}

pub fn run(command: &mut Command, timeout: Duration, limit: usize) -> io::Result<Output> {
    if timeout.is_zero() {
        return Ok(Output {
            status: None,
            log: String::new(),
        });
    }
    let mut log = tempfile::tempfile()?;
    let stdout = log.try_clone()?;
    let stderr = log.try_clone()?;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(stderr)
        .spawn()?;
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break Some(status);
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        thread::sleep(Duration::from_millis(10).min(timeout.saturating_sub(start.elapsed())));
    };
    let size = log.metadata()?.len();
    log.seek(SeekFrom::Start(0))?;
    let mut data = Vec::new();
    if size > limit as u64 {
        (&mut log).take((limit / 2) as u64).read_to_end(&mut data)?;
        data.extend_from_slice(b"\n[output truncated]\n");
        log.seek(SeekFrom::End(-((limit / 2) as i64)))?;
    }
    (&mut log).take(limit as u64).read_to_end(&mut data)?;
    Ok(Output {
        status,
        log: String::from_utf8_lossy(&data).into_owned(),
    })
}
