use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::try_set_len;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-set-len-{}-{}",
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
fn sets_len_when_free() {
    let path = temp_path();
    let file = open(&path);
    assert_eq!(try_set_len(&file, 2).unwrap(), true);
    assert_eq!(std::fs::metadata(&path).unwrap().len(), 2);
    let _ = std::fs::remove_file(path);
}

#[test]
fn busy_keeps_len() {
    let path = temp_path();
    let guard = open(&path);
    guard.try_lock().unwrap();
    let file = open(&path);
    assert_eq!(try_set_len(&file, 2).unwrap(), false);
    guard.unlock().unwrap();
    assert_eq!(std::fs::metadata(&path).unwrap().len(), 5);
    assert_eq!(try_set_len(&file, 2).unwrap(), true);
    assert_eq!(std::fs::metadata(&path).unwrap().len(), 2);
    let _ = std::fs::remove_file(path);
}
