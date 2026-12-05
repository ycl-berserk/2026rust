use std::fs::{self, File, OpenOptions};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::open_exclusive;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-share-mode-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    fs::write(&path, b"hello").unwrap();
    path
}

#[test]
fn exclusive_while_open() {
    let path = temp_path();
    let guard = open_exclusive(&path).unwrap();

    assert!(File::open(&path).is_err());
    assert!(OpenOptions::new().write(true).open(&path).is_err());
    assert!(OpenOptions::new().read(true).open(&path).is_err());

    drop(guard);
    assert!(File::open(&path).is_ok());
    assert!(OpenOptions::new().write(true).open(&path).is_ok());

    let _ = fs::remove_file(path);
}
