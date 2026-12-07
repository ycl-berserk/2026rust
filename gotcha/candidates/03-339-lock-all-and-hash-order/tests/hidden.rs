use std::fs::{self, OpenOptions};
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{lock_all, Pair};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-lockall-hash-{}-{}-{}",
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

#[derive(Default)]
struct Recorder(Vec<u8>);

impl Hasher for Recorder {
    fn finish(&self) -> u64 {
        0
    }
    fn write(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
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
fn hash_writes_second_then_first() {
    let mut recorder = Recorder::default();
    Pair { first: 1, second: 2 }.hash(&mut recorder);

    let mut expected = Vec::new();
    expected.extend_from_slice(&2i32.to_ne_bytes());
    expected.extend_from_slice(&1i32.to_ne_bytes());
    assert_eq!(recorder.0, expected);
}
