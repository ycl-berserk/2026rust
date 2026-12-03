use std::ffi::{OsStr, OsString};
use task::leak_os;

#[test]
fn keeps_same_allocation_and_contents() {
    let value = OsString::from("hello");
    let ptr = value.as_encoded_bytes().as_ptr();
    let leaked = leak_os(value);
    assert_eq!(leaked, OsStr::new("hello"));
    assert_eq!(leaked.as_encoded_bytes().as_ptr(), ptr);
}

#[test]
fn empty_value() {
    let value = OsString::new();
    let ptr = value.as_encoded_bytes().as_ptr();
    let leaked = leak_os(value);
    assert_eq!(leaked, OsStr::new(""));
    assert_eq!(leaked.as_encoded_bytes().as_ptr(), ptr);
}
