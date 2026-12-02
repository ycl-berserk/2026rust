use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::try_lock_available;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-bool-fn-{}-{}",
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
fn free_and_busy() {
    let path = temp_path();
    let guard = open(&path);
    assert_eq!(try_lock_available(&guard).unwrap(), true);
    guard.try_lock().unwrap();
    assert_eq!(try_lock_available(&guard).unwrap(), false);
    guard.unlock().unwrap();
    let _ = std::fs::remove_file(path);
}
