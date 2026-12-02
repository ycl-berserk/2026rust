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
