use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{lock_both_shared, Flags};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-cleanup-radix-{}-{}-{}",
        name,
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    fs::write(&path, b"x").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn shared_cleanup() {
    let pa = temp_path("a");
    let pb = temp_path("b");
    let a = open(&pa);
    let b = open(&pb);
    let blocker = open(&pb);
    blocker.try_lock().unwrap();

    assert_eq!(lock_both_shared(&a, &b).unwrap(), false);
    assert!(a.try_lock().is_ok());
    a.unlock().unwrap();
    blocker.unlock().unwrap();

    let _ = fs::remove_file(pa);
    let _ = fs::remove_file(pb);
}

#[test]
fn all_radix_formats() {
    assert_eq!(format!("{}", Flags(10)), "10");
    assert_eq!(format!("{:b}", Flags(10)), "1010");
    assert_eq!(format!("{:o}", Flags(10)), "12");
    assert_eq!(format!("{:x}", Flags(10)), "a");
    assert_eq!(format!("{:X}", Flags(10)), "A");
    assert_eq!(format!("{:08b}", Flags(10)), "00001010");
}
