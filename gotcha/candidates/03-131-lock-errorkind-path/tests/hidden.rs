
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

mod part3_tests {
use std::path::{Path, PathBuf};
use task::with_added_ext;

#[test]
fn appends_to_existing_extension() {
    assert_eq!(
        with_added_ext(Path::new("foo.tar"), "gz"),
        PathBuf::from("foo.tar.gz")
    );
    assert_eq!(
        with_added_ext(Path::new("foo.tar.gz"), "zip"),
        PathBuf::from("foo.tar.gz.zip")
    );
}

#[test]
fn appends_when_no_extension() {
    assert_eq!(
        with_added_ext(Path::new("foo"), "txt"),
        PathBuf::from("foo.txt")
    );
    assert_eq!(
        with_added_ext(Path::new("dir/foo"), "rs"),
        PathBuf::from("dir/foo.rs")
    );
}

#[test]
fn keeps_directory() {
    assert_eq!(
        with_added_ext(Path::new("a/b/c.txt"), "bak"),
        PathBuf::from("a/b/c.txt.bak")
    );
}

#[test]
fn empty_ext_is_identity() {
    let path = Path::new("foo.tar");
    assert_eq!(with_added_ext(path, ""), path.to_path_buf());
}

#[test]
fn dot_and_hidden_files() {
    assert_eq!(
        with_added_ext(Path::new(".bashrc"), "bak"),
        PathBuf::from(".bashrc.bak")
    );
    assert_eq!(
        with_added_ext(Path::new("foo."), "gz"),
        PathBuf::from("foo..gz")
    );
}

#[test]
fn non_utf8_extension_is_ok() {
    let path = Path::new("foo");
    let result = with_added_ext(path, "数据");
    assert_eq!(result, PathBuf::from("foo.数据"));
}

}
