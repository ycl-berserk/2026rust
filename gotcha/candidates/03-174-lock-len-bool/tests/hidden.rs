use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::try_len;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-len-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::write(&path, b"12345").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn len_when_free() {
    let path = temp_path();
    let file = open(&path);
    assert_eq!(try_len(&file).unwrap(), Some(5));
    let _ = std::fs::remove_file(path);
}

#[test]
fn exclusive_blocks_len() {
    let path = temp_path();
    let guard = open(&path);
    guard.try_lock().unwrap();
    let file = open(&path);

    assert_eq!(try_len(&file).unwrap(), None);
    guard.unlock().unwrap();
    assert_eq!(try_len(&file).unwrap(), Some(5));
    let _ = std::fs::remove_file(path);
}

#[test]
fn shared_allows_len() {
    let path = temp_path();
    let guard = open(&path);
    guard.try_lock_shared().unwrap();
    let file = open(&path);
    assert_eq!(try_len(&file).unwrap(), Some(5));
    guard.unlock().unwrap();
    let _ = std::fs::remove_file(path);
}
