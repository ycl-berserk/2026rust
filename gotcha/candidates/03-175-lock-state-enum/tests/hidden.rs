use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{try_exclusive, try_shared, LockState};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-state-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::write(&path, b"x").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn free_is_acquired() {
    let path = temp_path();
    let file = open(&path);
    assert_eq!(try_exclusive(&file).unwrap(), LockState::Acquired);
    assert_eq!(try_shared(&file).unwrap(), LockState::Acquired);
    let _ = std::fs::remove_file(path);
}

#[test]
fn exclusive_busy() {
    let path = temp_path();
    let guard = open(&path);
    guard.try_lock().unwrap();
    let file = open(&path);
    assert_eq!(try_exclusive(&file).unwrap(), LockState::Busy);
    assert_eq!(try_shared(&file).unwrap(), LockState::Busy);
    guard.unlock().unwrap();
    assert_eq!(try_exclusive(&file).unwrap(), LockState::Acquired);
    let _ = std::fs::remove_file(path);
}

#[test]
fn shared_busy_for_exclusive() {
    let path = temp_path();
    let guard = open(&path);
    guard.try_lock_shared().unwrap();
    let file = open(&path);
    assert_eq!(try_exclusive(&file).unwrap(), LockState::Busy);
    assert_eq!(try_shared(&file).unwrap(), LockState::Acquired);
    guard.unlock().unwrap();
    let _ = std::fs::remove_file(path);
}
