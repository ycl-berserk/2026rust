
mod part1_tests {
use std::any::TypeId;
use task::{same_type, type_id_of};

const U8: TypeId = type_id_of::<u8>();
const U16: TypeId = type_id_of::<u16>();

struct A;
struct B;

#[test]
fn type_id_works_in_const_context() {
    assert_eq!(U8, TypeId::of::<u8>());
    assert_eq!(U16, TypeId::of::<u16>());
    assert_ne!(U8, U16);
}

#[test]
fn same_type_primitives() {
    assert!(same_type::<u8, u8>());
    assert!(!same_type::<u8, u16>());
    assert!(same_type::<String, String>());
    assert!(!same_type::<String, &'static str>());
}

#[test]
fn same_type_custom() {
    assert!(same_type::<A, A>());
    assert!(!same_type::<A, B>());
    assert!(!same_type::<A, u8>());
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
