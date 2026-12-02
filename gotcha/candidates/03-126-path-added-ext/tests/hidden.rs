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
