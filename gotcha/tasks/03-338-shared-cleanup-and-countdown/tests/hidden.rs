use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{lock_both_shared, Countdown};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-cleanup-countdown-{}-{}-{}",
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
fn countdown_all_traits() {
    assert_eq!(Countdown::new(3).collect::<Vec<_>>(), vec![3, 2, 1, 0]);
    assert_eq!(Countdown::new(3).rev().collect::<Vec<_>>(), vec![0, 1, 2, 3]);
    let mut it = Countdown::new(3);
    assert_eq!(it.len(), 4);
    assert_eq!(it.next(), Some(3));
    assert_eq!(it.next_back(), Some(0));
    assert_eq!(it.len(), 2);
    assert_eq!(it.next(), Some(2));
    assert_eq!(it.next_back(), Some(1));
    assert_eq!(it.next(), None);
    assert_eq!(it.next_back(), None);
}
