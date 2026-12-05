use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::lock_all;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-lock-all-{}-{}-{}",
        name,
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
fn all_free() {
    let p1 = temp_path("a");
    let p2 = temp_path("b");
    let f1 = open(&p1);
    let f2 = open(&p2);

    assert_eq!(lock_all(&[&f1, &f2]).unwrap(), true);
    assert!(f1.try_lock().is_ok());
    f1.unlock().unwrap();
    assert!(f2.try_lock().is_ok());
    f2.unlock().unwrap();

    let _ = std::fs::remove_file(p1);
    let _ = std::fs::remove_file(p2);
}

#[test]
fn middle_busy_releases_previous() {
    let p1 = temp_path("c");
    let p2 = temp_path("d");
    let p3 = temp_path("e");
    let f1 = open(&p1);
    let f2 = open(&p2);
    let f3 = open(&p3);
    let blocker = open(&p2);
    blocker.try_lock().unwrap();

    assert_eq!(lock_all(&[&f1, &f2, &f3]).unwrap(), false);
    assert!(f1.try_lock().is_ok());
    f1.unlock().unwrap();
    assert!(f3.try_lock().is_ok());
    f3.unlock().unwrap();

    blocker.unlock().unwrap();
    let _ = std::fs::remove_file(p1);
    let _ = std::fs::remove_file(p2);
    let _ = std::fs::remove_file(p3);
}

#[test]
fn empty_slice() {
    assert_eq!(lock_all(&[]).unwrap(), true);
}
