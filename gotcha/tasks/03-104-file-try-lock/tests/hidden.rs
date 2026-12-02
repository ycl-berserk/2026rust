use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{lock_exclusive, try_lock_exclusive, unlock};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-file-lock-test-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .unwrap()
}

#[test]
fn exclusive_lock_blocks_other_handles() {
    let path = temp_path();
    std::fs::write(&path, b"lock me").unwrap();
    let first = open(&path);
    let second = open(&path);

    assert_eq!(try_lock_exclusive(&first).unwrap(), true);
    assert_eq!(
        try_lock_exclusive(&second).unwrap(),
        false,
        "第二个句柄应该拿不到排他锁"
    );

    unlock(&first).unwrap();
    assert_eq!(
        try_lock_exclusive(&second).unwrap(),
        true,
        "释放后第二个句柄应该能拿到"
    );
    unlock(&second).unwrap();

    drop(first);
    drop(second);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn lock_and_unlock_round_trip() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let file = open(&path);

    lock_exclusive(&file).unwrap();
    unlock(&file).unwrap();
    lock_exclusive(&file).unwrap();
    unlock(&file).unwrap();

    drop(file);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn lock_does_not_change_file_contents() {
    let path = temp_path();
    std::fs::write(&path, b"hello").unwrap();
    let file = open(&path);

    lock_exclusive(&file).unwrap();
    unlock(&file).unwrap();

    assert_eq!(std::fs::read(&path).unwrap(), b"hello");
    drop(file);
    let _ = std::fs::remove_file(&path);
}
