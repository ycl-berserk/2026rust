use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::try_append;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-append-bool-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::write(&path, b"").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new()
        .read(true)
        .write(true)
        .append(true)
        .open(path)
        .unwrap()
}

#[test]
fn appends_when_free() {
    let path = temp_path();
    let file = open(&path);
    assert_eq!(try_append(&file, b"abc").unwrap(), true);
    assert_eq!(try_append(&file, b"def").unwrap(), true);
    assert_eq!(std::fs::read(&path).unwrap(), b"abcdef");
    let _ = std::fs::remove_file(path);
}

#[test]
fn busy_returns_false() {
    let path = temp_path();
    let file = open(&path);
    let guard = open(&path);
    guard.try_lock().unwrap();

    assert_eq!(try_append(&file, b"abc").unwrap(), false);
    guard.unlock().unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"");
    assert_eq!(try_append(&file, b"abc").unwrap(), true);
    assert_eq!(std::fs::read(&path).unwrap(), b"abc");
    let _ = std::fs::remove_file(path);
}

#[test]
fn empty_data_is_ok() {
    let path = temp_path();
    let file = open(&path);
    assert_eq!(try_append(&file, b"").unwrap(), true);
    assert_eq!(std::fs::read(&path).unwrap(), b"");
    let _ = std::fs::remove_file(path);
}
