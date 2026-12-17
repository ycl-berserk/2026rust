use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{busy_len, exclusive_option, shared_option, Countdown};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-option-countdown-{}-{}",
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

    assert_eq!(exclusive_option(&a).unwrap(), Some(true));
    assert_eq!(shared_option(&a).unwrap(), Some(true));
    assert_eq!(busy_len(&a).unwrap(), (false, 5));

    a.try_lock().unwrap();
    assert_eq!(exclusive_option(&b).unwrap(), Some(false));
    assert_eq!(shared_option(&b).unwrap(), Some(false));
    assert_eq!(busy_len(&b).unwrap(), (true, 0));
    a.unlock().unwrap();

    let _ = fs::remove_file(path);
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
