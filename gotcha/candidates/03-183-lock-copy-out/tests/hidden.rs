use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::try_copy_out;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-copy-{}-{}",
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
fn copies_when_free() {
    let path = temp_path();
    let mut file = open(&path);
    let mut out = vec![b'!'];
    assert_eq!(try_copy_out(&mut file, &mut out).unwrap(), true);
    assert_eq!(out, b"!hello");
    let _ = std::fs::remove_file(path);
}

#[test]
fn busy_keeps_out() {
    let path = temp_path();
    let guard = open(&path);
    guard.try_lock().unwrap();
    let mut file = open(&path);
    let mut out = Vec::new();
    assert_eq!(try_copy_out(&mut file, &mut out).unwrap(), false);
    assert!(out.is_empty());
    guard.unlock().unwrap();
    assert_eq!(try_copy_out(&mut file, &mut out).unwrap(), true);
    assert_eq!(out, b"hello");
    let _ = std::fs::remove_file(path);
}
