use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use task::{lock_both_shared, make_waker, WakeCounter};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-cleanup-wake-{}-{}-{}",
        name,
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    fs::write(&path, b"x").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn shared_cleanup() {
    let pa = temp_path("a");
    let pb = temp_path("b");
    let a = open(&pa);
    let b = open(&pb);
    let blocker = open(&pb);
    blocker.try_lock().unwrap();

    assert_eq!(lock_both_shared(&a, &b).unwrap(), false);
    assert!(a.try_lock().is_ok());
    a.unlock().unwrap();
    blocker.unlock().unwrap();

    let _ = fs::remove_file(pa);
    let _ = fs::remove_file(pb);
}

#[test]
fn wake_counts() {
    let counter = Arc::new(WakeCounter::new());
    let waker = make_waker(counter.clone());
    waker.wake_by_ref();
    let clone = waker.clone();
    clone.wake_by_ref();
    waker.wake();
    assert_eq!(counter.count.load(Ordering::SeqCst), 3);
}
