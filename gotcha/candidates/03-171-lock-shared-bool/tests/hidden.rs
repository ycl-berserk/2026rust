use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{lock_shared, try_lock_shared, unlock};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-shared-{}-{}",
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
fn multiple_shared() {
    let path = temp_path();
    let first = open(&path);
    let second = open(&path);

    assert_eq!(try_lock_shared(&first).unwrap(), true);
    assert_eq!(try_lock_shared(&second).unwrap(), true);
    unlock(&first).unwrap();
    unlock(&second).unwrap();
    let _ = std::fs::remove_file(path);
}

#[test]
fn exclusive_blocks_shared() {
    let path = temp_path();
    let exclusive = open(&path);
    let shared = open(&path);

    assert!(exclusive.try_lock().is_ok());
    assert_eq!(try_lock_shared(&shared).unwrap(), false);
    unlock(&exclusive).unwrap();
    assert_eq!(try_lock_shared(&shared).unwrap(), true);
    unlock(&shared).unwrap();
    let _ = std::fs::remove_file(path);
}

#[test]
fn blocking_shared_works() {
    let path = temp_path();
    let file = open(&path);
    lock_shared(&file).unwrap();
    unlock(&file).unwrap();
    let _ = std::fs::remove_file(path);
}
