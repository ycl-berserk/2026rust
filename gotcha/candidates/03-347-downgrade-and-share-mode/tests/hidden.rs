use std::fs::{self, File, OpenOptions};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::RwLock;
use task::{open_exclusive, recover_and_downgrade};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct State(u32);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-downgrade-share-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    fs::write(&path, b"hello").unwrap();
    path
}

#[test]
fn recovers_and_downgrades() {
    let lock = RwLock::new(State(1));
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let _guard = lock.write().unwrap();
        panic!("boom");
    }));
    let rg = recover_and_downgrade(&lock, |s| s.0 += 10);
    assert_eq!(rg.0, 11);
    assert!(lock.try_write().is_err());
    drop(rg);
    assert_eq!(lock.write().unwrap_or_else(|p| p.into_inner()).0, 11);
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
