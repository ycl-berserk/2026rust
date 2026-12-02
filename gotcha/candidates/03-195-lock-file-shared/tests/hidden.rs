use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::try_shared_path;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-shared-path-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::write(&path, b"x").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn free_is_true() {
    let path = temp_path();
    assert_eq!(try_shared_path(&path).unwrap(), true);
    let _ = std::fs::remove_file(path);
}

#[test]
fn exclusive_blocks_shared() {
    let path = temp_path();
    let guard = open(&path);
    guard.try_lock().unwrap();
    assert_eq!(try_shared_path(&path).unwrap(), false);
    guard.unlock().unwrap();
    assert_eq!(try_shared_path(&path).unwrap(), true);
    let _ = std::fs::remove_file(path);
}
