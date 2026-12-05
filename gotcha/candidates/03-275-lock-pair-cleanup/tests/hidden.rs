use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::lock_both;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-lock-pair-{}-{}-{}",
        name,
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
fn both_free() {
    let pa = temp_path("a");
    let pb = temp_path("b");
    let a = open(&pa);
    let b = open(&pb);

    assert_eq!(lock_both(&a, &b).unwrap(), true);
    assert!(a.try_lock().is_ok());
    a.unlock().unwrap();
    assert!(b.try_lock().is_ok());
    b.unlock().unwrap();

    let _ = std::fs::remove_file(pa);
    let _ = std::fs::remove_file(pb);
}

#[test]
fn second_busy_does_not_leak_first_lock() {
    let pa = temp_path("a");
    let pb = temp_path("b");
    let a = open(&pa);
    let b = open(&pb);
    let blocker = open(&pb);
    blocker.try_lock().unwrap();

    assert_eq!(lock_both(&a, &b).unwrap(), false);

    // a must be unlocked again; otherwise this fails.
    assert!(a.try_lock().is_ok());
    a.unlock().unwrap();
    blocker.unlock().unwrap();

    let _ = std::fs::remove_file(pa);
    let _ = std::fs::remove_file(pb);
}

#[test]
fn first_busy_returns_false() {
    let pa = temp_path("a");
    let pb = temp_path("b");
    let a = open(&pa);
    let b = open(&pb);
    let blocker = open(&pa);
    blocker.try_lock().unwrap();

    assert_eq!(lock_both(&a, &b).unwrap(), false);
    blocker.unlock().unwrap();

    let _ = std::fs::remove_file(pa);
    let _ = std::fs::remove_file(pb);
}
