use std::cell::Cell;
use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{
    cells, lock_exclusive, make_pipe, pipe_round_trip, set_at, try_lock_exclusive, unlock,
};
use std::io::{Read, Write};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-sys-bundle-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    path
}

#[test]
fn pipe_basic_and_eof() {
    let (mut reader, mut writer) = make_pipe().unwrap();
    writer.write_all(b"abc").unwrap();
    drop(writer);
    let mut text = String::new();
    reader.read_to_string(&mut text).unwrap();
    assert_eq!(text, "abc");
}

#[test]
fn pipe_round_trip_sizes() {
    assert_eq!(pipe_round_trip(b"").unwrap(), Vec::<u8>::new());
    assert_eq!(pipe_round_trip(b"hello").unwrap(), b"hello");
    assert_eq!(pipe_round_trip(&[0, 1, 2, 255]).unwrap(), vec![0, 1, 2, 255]);

    let data: Vec<u8> = (0..1024 * 1024).map(|index| (index % 251) as u8).collect();
    assert_eq!(pipe_round_trip(&data).unwrap(), data);
}

#[test]
fn file_lock_exclusive() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let first = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .unwrap();
    let second = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .unwrap();

    assert_eq!(try_lock_exclusive(&first).unwrap(), true);
    assert_eq!(try_lock_exclusive(&second).unwrap(), false);
    unlock(&first).unwrap();
    assert_eq!(try_lock_exclusive(&second).unwrap(), true);
    unlock(&second).unwrap();

    lock_exclusive(&first).unwrap();
    unlock(&first).unwrap();

    drop(first);
    drop(second);
    let _ = std::fs::remove_file(path);
}

#[test]
fn cell_slots_share_storage() {
    let cell = Cell::new([10u8, 20, 30, 40]);
    let slots = cells(&cell);
    slots[0].set(1);
    slots[3].set(4);
    assert_eq!(cell.get(), [1, 20, 30, 4]);

    cell.set([7, 8, 9, 10]);
    assert_eq!(slots[0].get(), 7);
    assert_eq!(slots[3].get(), 10);
}

#[test]
fn cell_set_at_bounds_and_zero() {
    let cell = Cell::new([0u8; 4]);
    assert!(set_at(&cell, 0, 11));
    assert!(set_at(&cell, 3, 44));
    assert!(!set_at(&cell, 4, 99));
    assert!(!set_at(&cell, usize::MAX, 99));
    assert_eq!(cell.get(), [11, 0, 0, 44]);

    let empty = Cell::new([0u8; 0]);
    assert_eq!(cells(&empty).len(), 0);
    assert!(!set_at(&empty, 0, 1));
}

#[test]
fn cell_large() {
    let mut initial = [0u8; 32];
    for (index, slot) in initial.iter_mut().enumerate() {
        *slot = index as u8;
    }
    let cell = Cell::new(initial);
    for index in 0..32 {
        assert!(set_at(&cell, index, 255 - index as u8));
    }
    let values = cell.get();
    for index in 0..32 {
        assert_eq!(values[index], 255 - index as u8);
    }
}
