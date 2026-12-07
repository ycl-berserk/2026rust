use std::hash::{Hash, Hasher};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::RwLock;
use task::{recover_and_downgrade, Pair};

struct State(u32);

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
fn recovers_and_downgrades() {
    let lock = RwLock::new(State(1));
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let _guard = lock.write().unwrap();
        panic!("boom");
    }));
    let rg = recover_and_downgrade(&lock, |s| s.0 += 10);
    assert_eq!(rg.0, 11);
    assert!(lock.try_write().is_err());
    drop(rg);
    assert_eq!(lock.write().unwrap_or_else(|p| p.into_inner()).0, 11);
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
