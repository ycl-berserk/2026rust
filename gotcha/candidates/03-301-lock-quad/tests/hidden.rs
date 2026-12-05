use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{busy_len, busy_option, exclusive_flag, shared_flag};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-lock-quad-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::write(&path, b"hello").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn states() {
    let path = temp_path();
    let a = open(&path);
    let b = open(&path);

    assert_eq!(exclusive_flag(&a).unwrap(), true);
    assert_eq!(shared_flag(&a).unwrap(), true);
    assert_eq!(busy_option(&a).unwrap(), Some(false));
    assert_eq!(busy_len(&a).unwrap(), (false, 5));

    a.try_lock().unwrap();
    assert_eq!(exclusive_flag(&b).unwrap(), false);
    assert_eq!(shared_flag(&b).unwrap(), false);
    assert_eq!(busy_option(&b).unwrap(), Some(true));
    assert_eq!(busy_len(&b).unwrap(), (true, 0));
    a.unlock().unwrap();

    assert_eq!(exclusive_flag(&b).unwrap(), true);
    assert_eq!(shared_flag(&b).unwrap(), true);
    assert_eq!(busy_option(&b).unwrap(), Some(false));
    assert_eq!(busy_len(&b).unwrap(), (false, 5));

    let _ = std::fs::remove_file(path);
}
