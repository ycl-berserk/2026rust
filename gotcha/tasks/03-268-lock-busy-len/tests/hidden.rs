use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::busy_and_len;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-busy-len-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::write(&path, b"hello").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn states() {
    let path = temp_path();
    let guard = open(&path);
    assert_eq!(busy_and_len(&guard).unwrap(), (false, 5));
    guard.try_lock().unwrap();
    assert_eq!(busy_and_len(&guard).unwrap(), (true, 0));
    guard.unlock().unwrap();
    let _ = std::fs::remove_file(path);
}

#[test]
fn empty_file() {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-busy-len-empty-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::write(&path, b"").unwrap();
    let guard = open(&path);
    assert_eq!(busy_and_len(&guard).unwrap(), (false, 0));
    let _ = std::fs::remove_file(path);
}
