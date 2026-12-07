use std::fs::{self, OpenOptions};
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{busy_len, exclusive_ok, shared_ok, Pair};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-trio-hash-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    fs::write(&path, b"hello").unwrap();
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
fn hash_writes_second_then_first() {
    let mut recorder = Recorder::default();
    Pair { first: 1, second: 2 }.hash(&mut recorder);

    let mut expected = Vec::new();
    expected.extend_from_slice(&2i32.to_ne_bytes());
    expected.extend_from_slice(&1i32.to_ne_bytes());
    assert_eq!(recorder.0, expected);
}
