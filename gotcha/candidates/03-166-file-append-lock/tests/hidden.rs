use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::append_line;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path(tag: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-append-{}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst),
        tag
    ));
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)
        .unwrap()
}

#[test]
fn appends_lines() {
    let path = temp_path("basic");
    assert_eq!(append_line(&path, "a").unwrap(), true);
    assert_eq!(append_line(&path, "b").unwrap(), true);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "a\nb\n");
    let _ = std::fs::remove_file(path);
}

#[test]
fn busy_returns_false_and_does_not_write() {
    let path = temp_path("busy");
    std::fs::write(&path, b"old\n").unwrap();
    let guard = open(&path);
    guard.try_lock().unwrap();

    assert_eq!(append_line(&path, "new").unwrap(), false);

    guard.unlock().unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "old\n");
    assert_eq!(append_line(&path, "new").unwrap(), true);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "old\nnew\n");
    let _ = std::fs::remove_file(path);
}

#[test]
fn empty_line() {
    let path = temp_path("empty");
    assert_eq!(append_line(&path, "").unwrap(), true);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "\n");
    let _ = std::fs::remove_file(path);
}
