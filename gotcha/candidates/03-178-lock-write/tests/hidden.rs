use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::try_write;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-write-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::write(&path, b"old").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn writes_when_free() {
    let path = temp_path();
    let mut file = open(&path);
    assert_eq!(try_write(&mut file, b"new").unwrap(), true);
    assert_eq!(std::fs::read(&path).unwrap(), b"new");
    let _ = std::fs::remove_file(path);
}

#[test]
fn busy_keeps_content() {
    let path = temp_path();
    let guard = open(&path);
    guard.try_lock().unwrap();
    let mut file = open(&path);

    assert_eq!(try_write(&mut file, b"new").unwrap(), false);
    guard.unlock().unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"old");
    assert_eq!(try_write(&mut file, b"new").unwrap(), true);
    assert_eq!(std::fs::read(&path).unwrap(), b"new");
    let _ = std::fs::remove_file(path);
}
