use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::try_read_exclusive;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-read-exclusive-{}-{}",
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
    assert_eq!(
        try_read_exclusive(&mut file).unwrap(),
        Some("hello".to_string())
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn busy_returns_none() {
    let path = temp_path();
    let guard = open(&path);
    guard.try_lock().unwrap();
    let mut file = open(&path);

    assert_eq!(try_read_exclusive(&mut file).unwrap(), None);
    guard.unlock().unwrap();
    assert_eq!(
        try_read_exclusive(&mut file).unwrap(),
        Some("hello".to_string())
    );
    let _ = std::fs::remove_file(path);
}
