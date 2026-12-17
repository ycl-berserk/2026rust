use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{busy_len, exclusive_ok, lock_both_shared, shared_ok};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-shared-trio-{}-{}-{}",
        name,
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
fn lock_states() {
    let path = temp_path("c");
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
