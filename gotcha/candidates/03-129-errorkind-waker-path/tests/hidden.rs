
mod part1_tests {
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

mod part2_tests {
use std::task::Waker;
use task::noop_waker;

const W: &'static Waker = noop_waker();

#[test]
fn usable_in_const_context() {
    W.wake_by_ref();
    W.wake_by_ref();
}

#[test]
fn clone_is_usable() {
    let a = noop_waker();
    let b = a.clone();
    b.wake_by_ref();
    a.wake_by_ref();
}

#[test]
fn wake_consumes_clone_without_panic() {
    let a = noop_waker().clone();
    let b = a.clone();
    a.wake();
    b.wake_by_ref();
}

#[test]
fn two_static_wakers_are_usable() {
    noop_waker().wake_by_ref();
    noop_waker().wake_by_ref();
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
