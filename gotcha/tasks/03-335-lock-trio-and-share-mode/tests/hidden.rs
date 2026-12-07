use std::fs::{self, File, OpenOptions};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{busy_len, exclusive_ok, open_exclusive, shared_ok};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-trio-share-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    fs::write(&path, b"hello").unwrap();
    path
}

fn open(path: &PathBuf) -> File {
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

    assert_eq!(exclusive_ok(&b).unwrap(), true);
    assert_eq!(shared_ok(&b).unwrap(), true);
    assert_eq!(busy_len(&b).unwrap(), (false, 5));

    let _ = fs::remove_file(path);
}

#[test]
fn exclusive_share_mode() {
    let path = temp_path();
    let guard = open_exclusive(&path).unwrap();
    assert!(File::open(&path).is_err());
    assert!(OpenOptions::new().write(true).open(&path).is_err());
    drop(guard);
    assert!(File::open(&path).is_ok());
    let _ = fs::remove_file(path);
}
