
mod part1_tests {
use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{lock_shared, try_lock_exclusive, try_lock_shared, unlock};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-lock-shared-test-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn multiple_shared_locks_allowed() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let first = open(&path);
    let second = open(&path);

    assert_eq!(try_lock_shared(&first).unwrap(), true);
    assert_eq!(try_lock_shared(&second).unwrap(), true);
    unlock(&first).unwrap();
    unlock(&second).unwrap();

    drop(first);
    drop(second);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn exclusive_blocked_by_shared() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let shared = open(&path);
    let exclusive = open(&path);

    assert_eq!(try_lock_shared(&shared).unwrap(), true);
    assert_eq!(try_lock_exclusive(&exclusive).unwrap(), false);
    unlock(&shared).unwrap();
    assert_eq!(try_lock_exclusive(&exclusive).unwrap(), true);
    unlock(&exclusive).unwrap();

    drop(shared);
    drop(exclusive);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn shared_blocked_by_exclusive() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let exclusive = open(&path);
    let shared = open(&path);

    assert_eq!(try_lock_exclusive(&exclusive).unwrap(), true);
    assert_eq!(try_lock_shared(&shared).unwrap(), false);
    unlock(&exclusive).unwrap();
    assert_eq!(try_lock_shared(&shared).unwrap(), true);
    unlock(&shared).unwrap();

    drop(exclusive);
    drop(shared);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn blocking_shared_lock_works() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let file = open(&path);
    lock_shared(&file).unwrap();
    unlock(&file).unwrap();
    drop(file);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn lock_does_not_change_contents() {
    let path = temp_path();
    std::fs::write(&path, b"hello").unwrap();
    let file = open(&path);
    lock_shared(&file).unwrap();
    unlock(&file).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"hello");
    drop(file);
    let _ = std::fs::remove_file(&path);
}

}

mod part2_tests {
use std::task::Waker;
use task::noop_waker;

fn assert_owned(_: Waker) {}

#[test]
fn returns_owned_waker() {
    let waker: Waker = noop_waker();
    assert_owned(waker);
}

#[test]
fn wake_is_noop() {
    let waker = noop_waker();
    waker.wake_by_ref();
    waker.wake_by_ref();
}

#[test]
fn clone_is_usable() {
    let waker = noop_waker();
    let cloned = waker.clone();
    cloned.wake();
    waker.wake_by_ref();
}

#[test]
fn can_move_into_thread() {
    let waker = noop_waker();
    let handle = std::thread::spawn(move || {
        waker.wake_by_ref();
        waker.wake();
    });
    handle.join().unwrap();
}

}

mod part3_tests {
use std::io::{Error, ErrorKind};
use task::{classify, Kind};

#[test]
fn would_block() {
    assert_eq!(classify(&Error::from(ErrorKind::WouldBlock)), Kind::WouldBlock);
}

#[test]
fn crosses_devices() {
    assert_eq!(
        classify(&Error::from(ErrorKind::CrossesDevices)),
        Kind::CrossesDevices
    );
}

#[test]
fn quota_exceeded() {
    assert_eq!(
        classify(&Error::from(ErrorKind::QuotaExceeded)),
        Kind::QuotaExceeded
    );
}

#[test]
fn others() {
    for kind in [
        ErrorKind::NotFound,
        ErrorKind::PermissionDenied,
        ErrorKind::AlreadyExists,
        ErrorKind::InvalidInput,
        ErrorKind::TimedOut,
        ErrorKind::Interrupted,
        ErrorKind::UnexpectedEof,
        ErrorKind::Other,
    ] {
        assert_eq!(classify(&Error::from(kind)), Kind::Other, "kind={kind:?}");
    }
}

#[test]
fn custom_error_with_message() {
    let error = Error::new(ErrorKind::CrossesDevices, "cross-device link");
    assert_eq!(classify(&error), Kind::CrossesDevices);
}

#[test]
fn does_not_panic_on_last_os_error() {
    let _ = classify(&Error::last_os_error());
}

}
