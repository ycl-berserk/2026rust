use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::try_read_all;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-read-bool-{}-{}",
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
fn reads_when_free() {
    let path = temp_path();
    let mut file = open(&path);
    assert_eq!(try_read_all(&mut file).unwrap(), Some("hello".to_string()));
    let _ = std::fs::remove_file(path);
}

#[test]
fn exclusive_blocks_read() {
    let path = temp_path();
    let guard = open(&path);
    guard.try_lock().unwrap();
    let mut file = open(&path);

    assert_eq!(try_read_all(&mut file).unwrap(), None);
    guard.unlock().unwrap();
    assert_eq!(try_read_all(&mut file).unwrap(), Some("hello".to_string()));
    let _ = std::fs::remove_file(path);
}

#[test]
fn shared_allows_read() {
    let path = temp_path();
    let guard = open(&path);
    guard.try_lock_shared().unwrap();
    let mut file = open(&path);
    assert_eq!(try_read_all(&mut file).unwrap(), Some("hello".to_string()));
    guard.unlock().unwrap();
    let _ = std::fs::remove_file(path);
}
