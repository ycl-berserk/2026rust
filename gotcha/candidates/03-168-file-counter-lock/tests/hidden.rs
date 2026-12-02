use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::increment_counter;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path(tag: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-counter-{}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst),
        tag
    ));
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn increments_from_empty() {
    let path = temp_path("empty");
    assert_eq!(increment_counter(&path).unwrap(), Some(1));
    assert_eq!(increment_counter(&path).unwrap(), Some(2));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "2");
    let _ = std::fs::remove_file(path);
}

#[test]
fn increments_existing() {
    let path = temp_path("existing");
    std::fs::write(&path, b"41").unwrap();
    assert_eq!(increment_counter(&path).unwrap(), Some(42));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "42");
    let _ = std::fs::remove_file(path);
}

#[test]
fn busy_returns_none_and_keeps_value() {
    let path = temp_path("busy");
    std::fs::write(&path, b"7").unwrap();
    let guard = open(&path);
    guard.try_lock().unwrap();

    assert_eq!(increment_counter(&path).unwrap(), None);

    guard.unlock().unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "7");
    assert_eq!(increment_counter(&path).unwrap(), Some(8));
    let _ = std::fs::remove_file(path);
}

#[test]
fn invalid_content_is_error() {
    let path = temp_path("invalid");
    std::fs::write(&path, b"not-a-number").unwrap();
    let err = increment_counter(&path).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "not-a-number");
    let _ = std::fs::remove_file(path);
}
