use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use task::{busy_len, exclusive_ok, make_waker, shared_ok, WakeCounter};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-trio-wake-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    fs::write(&path, b"hello").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn lock_states() {
    let path = temp_path();
    let a = open(&path);
    let b = open(&path);

    assert_eq!(exclusive_ok(&a).unwrap(), true);
    assert_eq!(shared_ok(&a).unwrap(), true);
    assert_eq!(busy_len(&a).unwrap(), (false, 5));

    a.try_lock().unwrap();
    assert_eq!(exclusive_ok(&b).unwrap(), false);
    assert_eq!(shared_ok(&b).unwrap(), false);
    assert_eq!(busy_len(&b).unwrap(), (true, 0));
    a.unlock().unwrap();

    let _ = fs::remove_file(path);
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
