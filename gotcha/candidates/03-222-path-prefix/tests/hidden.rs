use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use task::{add_extension, add_extension_in_place, file_prefix};

#[test]
fn prefix_examples() {
    assert_eq!(file_prefix(Path::new("foo.rs")), Some(OsStr::new("foo")));
    assert_eq!(file_prefix(Path::new("foo.tar.gz")), Some(OsStr::new("foo")));
    assert_eq!(file_prefix(Path::new(".config")), Some(OsStr::new(".config")));
    assert_eq!(file_prefix(Path::new(".config.toml")), Some(OsStr::new(".config")));
    assert_eq!(file_prefix(Path::new("/")), None);
    assert_eq!(file_prefix(Path::new("")), None);
}

#[test]
fn appends_not_replaces() {
    assert_eq!(
        add_extension(Path::new("foo.tar"), "gz"),
        Some(PathBuf::from("foo.tar.gz"))
    );
    assert_eq!(
        add_extension(Path::new("foo.tar.gz"), "zip"),
        Some(PathBuf::from("foo.tar.gz.zip"))
    );
    assert_eq!(
        add_extension(Path::new(".config"), "bak"),
        Some(PathBuf::from(".config.bak"))
    );
}

#[test]
fn empty_extension_keeps_path() {
    assert_eq!(
        add_extension(Path::new("foo.tar.gz"), ""),
        Some(PathBuf::from("foo.tar.gz"))
    );
    let mut path = PathBuf::from("foo.tar.gz");
    assert!(add_extension_in_place(&mut path, ""));
    assert_eq!(path, PathBuf::from("foo.tar.gz"));
}

#[test]
fn no_file_name() {
    assert_eq!(add_extension(Path::new("/"), "txt"), None);
    let mut path = PathBuf::from("/");
    assert!(!add_extension_in_place(&mut path, "txt"));
    assert_eq!(path, PathBuf::from("/"));
}

#[test]
fn in_place_appends() {
    let mut path = PathBuf::from("a/b/c.txt");
    assert!(add_extension_in_place(&mut path, "bak"));
    assert_eq!(path, PathBuf::from("a/b/c.txt.bak"));
    assert!(add_extension_in_place(&mut path, "zip"));
    assert_eq!(path, PathBuf::from("a/b/c.txt.bak.zip"));
}

#[test]
fn unicode_extension() {
    assert_eq!(
        add_extension(Path::new("数据"), "备份"),
        Some(PathBuf::from("数据.备份"))
    );
}

