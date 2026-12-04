use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::is_busy_option;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-shape-{}-{}",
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
    assert_eq!(is_busy_option(&guard).unwrap(), Some(false));
    guard.try_lock().unwrap();
    assert_eq!(is_busy_option(&guard).unwrap(), Some(true));
    guard.unlock().unwrap();
    let _ = std::fs::remove_file(path);
}
