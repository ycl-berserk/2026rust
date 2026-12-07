use std::io::{Read, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::RwLock;
use std::thread;
use task::{make_pipe, recover_and_downgrade};

struct State(u32);

#[test]
fn recovers_and_downgrades() {
    let lock = RwLock::new(State(1));
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let _guard = lock.write().unwrap();
        panic!("boom");
    }));
    assert!(lock.is_poisoned());

    let rg = recover_and_downgrade(&lock, |s| s.0 += 10);
    assert_eq!(rg.0, 11);
    assert!(lock.try_write().is_err());
    drop(rg);

    let guard = lock.write().unwrap_or_else(|p| p.into_inner());
    assert_eq!(guard.0, 11);
}

#[test]
fn healthy_lock() {
    let lock = RwLock::new(State(5));
    let rg = recover_and_downgrade(&lock, |s| s.0 *= 2);
    assert_eq!(rg.0, 10);
    assert!(lock.try_write().is_err());
    drop(rg);
    assert_eq!(lock.read().unwrap().0, 10);
}

#[test]
fn pipe_roundtrip_and_eof() {
    let (mut reader, mut writer) = make_pipe().unwrap();
    let handle = thread::spawn(move || {
        writer.write_all(b"hello pipe").unwrap();
        writer.flush().unwrap();
        drop(writer);
    });
    let mut buffer = Vec::new();
    reader.read_to_end(&mut buffer).unwrap();
    assert_eq!(buffer, b"hello pipe");
    handle.join().unwrap();
}
