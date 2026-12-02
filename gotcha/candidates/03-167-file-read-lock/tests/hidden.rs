use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::read_locked;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path(tag: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-read-{}-{}-{}",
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
fn reads_contents() {
    let path = temp_path("basic");
    std::fs::write(&path, b"hello").unwrap();
    assert_eq!(read_locked(&path).unwrap(), Some("hello".to_string()));
    let _ = std::fs::remove_file(path);
}

#[test]
fn exclusive_lock_blocks_shared() {
    let path = temp_path("exclusive");
    std::fs::write(&path, b"hello").unwrap();
    let guard = open(&path);
    guard.try_lock().unwrap();

    assert_eq!(read_locked(&path).unwrap(), None);

    guard.unlock().unwrap();
    assert_eq!(read_locked(&path).unwrap(), Some("hello".to_string()));
    let _ = std::fs::remove_file(path);
}

#[test]
fn shared_lock_allows_shared_read() {
    let path = temp_path("shared");
    std::fs::write(&path, b"hello").unwrap();
    let guard = open(&path);
    guard.try_lock_shared().unwrap();

    assert_eq!(read_locked(&path).unwrap(), Some("hello".to_string()));
    guard.unlock().unwrap();
    let _ = std::fs::remove_file(path);
}

#[test]
fn missing_file_is_error() {
    let path = temp_path("missing");
    assert!(read_locked(&path).is_err());
}
