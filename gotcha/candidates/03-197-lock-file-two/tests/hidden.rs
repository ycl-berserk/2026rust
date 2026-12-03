use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::try_lock_two_paths;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path(tag: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-two-{}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst),
        tag
    ));
    std::fs::write(&path, b"x").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn locks_two_when_free() {
    let a = temp_path("a");
    let b = temp_path("b");
    assert_eq!(try_lock_two_paths(&a, &b).unwrap(), true);
    let _ = std::fs::remove_file(a);
    let _ = std::fs::remove_file(b);
}

#[test]
fn second_busy_releases_first() {
    let a = temp_path("a");
    let b = temp_path("b");
    let guard = open(&b);
    guard.try_lock().unwrap();
    assert_eq!(try_lock_two_paths(&a, &b).unwrap(), false);

    let probe = open(&a);
    assert!(probe.try_lock().is_ok());
    probe.unlock().unwrap();
    guard.unlock().unwrap();
    let _ = std::fs::remove_file(a);
    let _ = std::fs::remove_file(b);
}
