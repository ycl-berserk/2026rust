use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{busy_len, exclusive_ok, shared_ok, Flags};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-trio-radix-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    fs::write(&path, b"hello").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn lock_states() {
    let path = temp_path();
    let a = open(&path);
    let b = open(&path);

    assert_eq!(exclusive_ok(&a).unwrap(), true);
    assert_eq!(shared_ok(&a).unwrap(), true);
    assert_eq!(busy_len(&a).unwrap(), (false, 5));

    a.try_lock().unwrap();
    assert_eq!(exclusive_ok(&b).unwrap(), false);
    assert_eq!(shared_ok(&b).unwrap(), false);
    assert_eq!(busy_len(&b).unwrap(), (true, 0));
    a.unlock().unwrap();

    let _ = fs::remove_file(path);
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
