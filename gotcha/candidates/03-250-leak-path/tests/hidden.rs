use std::path::{Path, PathBuf};
use task::leak_path;

#[test]
fn keeps_same_allocation_and_contents() {
    let path = PathBuf::from("a/b/c.txt");
    let ptr = path.as_os_str().as_encoded_bytes().as_ptr();
    let leaked = leak_path(path);
    assert_eq!(leaked, Path::new("a/b/c.txt"));
    assert_eq!(leaked.as_os_str().as_encoded_bytes().as_ptr(), ptr);
}

#[test]
fn empty_path() {
    let path = PathBuf::new();
    let ptr = path.as_os_str().as_encoded_bytes().as_ptr();
    let leaked = leak_path(path);
    assert_eq!(leaked, Path::new(""));
    assert_eq!(leaked.as_os_str().as_encoded_bytes().as_ptr(), ptr);
}
