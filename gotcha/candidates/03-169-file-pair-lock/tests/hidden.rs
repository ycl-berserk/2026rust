use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::lock_both;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path(tag: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-pair-{}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst),
        tag
    ));
    std::fs::write(&path, b"x").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn locks_both() {
    let a_path = temp_path("a");
    let b_path = temp_path("b");
    let a = open(&a_path);
    let b = open(&b_path);

    assert_eq!(lock_both(&a, &b).unwrap(), true);
    a.unlock().unwrap();
    b.unlock().unwrap();
    let _ = std::fs::remove_file(a_path);
    let _ = std::fs::remove_file(b_path);
}

#[test]
fn first_busy_returns_false() {
    let a_path = temp_path("a");
    let b_path = temp_path("b");
    let a = open(&a_path);
    let b = open(&b_path);
    let guard = open(&a_path);
    guard.try_lock().unwrap();

    assert_eq!(lock_both(&a, &b).unwrap(), false);
    guard.unlock().unwrap();
    let _ = std::fs::remove_file(a_path);
    let _ = std::fs::remove_file(b_path);
}

#[test]
fn second_busy_releases_first() {
    let a_path = temp_path("a");
    let b_path = temp_path("b");
    let a = open(&a_path);
    let b = open(&b_path);
    let guard = open(&b_path);
    guard.try_lock().unwrap();

    assert_eq!(lock_both(&a, &b).unwrap(), false);

    // a 必须已经被释放：另一个句柄现在应该能拿到 a 的锁。
    let probe = open(&a_path);
    assert!(probe.try_lock().is_ok());
    probe.unlock().unwrap();
    guard.unlock().unwrap();
    let _ = std::fs::remove_file(a_path);
    let _ = std::fs::remove_file(b_path);
}
