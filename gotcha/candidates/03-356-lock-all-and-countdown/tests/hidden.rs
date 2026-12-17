use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{lock_all, Countdown};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-lockall-countdown-{}-{}-{}",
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
fn lock_all_cleanup() {
    let p1 = temp_path("a");
    let p2 = temp_path("b");
    let p3 = temp_path("c");
    let f1 = open(&p1);
    let f2 = open(&p2);
    let f3 = open(&p3);
    let blocker = open(&p2);
    blocker.try_lock().unwrap();

    assert_eq!(lock_all(&[&f1, &f2, &f3]).unwrap(), false);
    assert!(f1.try_lock().is_ok());
    f1.unlock().unwrap();
    assert!(f3.try_lock().is_ok());
    f3.unlock().unwrap();
    blocker.unlock().unwrap();
    assert_eq!(lock_all(&[]).unwrap(), true);

    let _ = fs::remove_file(p1);
    let _ = fs::remove_file(p2);
    let _ = fs::remove_file(p3);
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
