use std::ffi::{CStr, CString};
use std::path::PathBuf;
use task::{cstring_equals, path_equals};

#[test]
fn path_buf_equals_str() {
    assert!(path_equals(PathBuf::from("alpha"), "alpha"));
    assert!(!path_equals(PathBuf::from("alpha"), "beta"));
    assert!(path_equals(PathBuf::from("a/b"), "a/b"));
    assert!(!path_equals(PathBuf::from("a/b"), "a/c"));
}

#[test]
fn cstring_equals_cstr() {
    let cstring = CString::new("hello").unwrap();
    let cstr = CStr::from_bytes_with_nul(b"hello\0").unwrap();
    assert!(cstring_equals(cstring, cstr));

    let cstring = CString::new("hello").unwrap();
    let cstr = CStr::from_bytes_with_nul(b"world\0").unwrap();
    assert!(!cstring_equals(cstring, cstr));
}

#[test]
fn empty_values() {
    assert!(path_equals(PathBuf::from(""), ""));
    assert!(cstring_equals(
        CString::new("").unwrap(),
        CStr::from_bytes_with_nul(b"\0").unwrap()
    ));
}
