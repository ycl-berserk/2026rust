
mod part1_tests {
use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{lock_shared, try_lock_exclusive, try_lock_shared, unlock};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-lock-shared-test-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn multiple_shared_locks_allowed() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let first = open(&path);
    let second = open(&path);

    assert_eq!(try_lock_shared(&first).unwrap(), true);
    assert_eq!(try_lock_shared(&second).unwrap(), true);
    unlock(&first).unwrap();
    unlock(&second).unwrap();

    drop(first);
    drop(second);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn exclusive_blocked_by_shared() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let shared = open(&path);
    let exclusive = open(&path);

    assert_eq!(try_lock_shared(&shared).unwrap(), true);
    assert_eq!(try_lock_exclusive(&exclusive).unwrap(), false);
    unlock(&shared).unwrap();
    assert_eq!(try_lock_exclusive(&exclusive).unwrap(), true);
    unlock(&exclusive).unwrap();

    drop(shared);
    drop(exclusive);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn shared_blocked_by_exclusive() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let exclusive = open(&path);
    let shared = open(&path);

    assert_eq!(try_lock_exclusive(&exclusive).unwrap(), true);
    assert_eq!(try_lock_shared(&shared).unwrap(), false);
    unlock(&exclusive).unwrap();
    assert_eq!(try_lock_shared(&shared).unwrap(), true);
    unlock(&shared).unwrap();

    drop(exclusive);
    drop(shared);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn blocking_shared_lock_works() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let file = open(&path);
    lock_shared(&file).unwrap();
    unlock(&file).unwrap();
    drop(file);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn lock_does_not_change_contents() {
    let path = temp_path();
    std::fs::write(&path, b"hello").unwrap();
    let file = open(&path);
    lock_shared(&file).unwrap();
    unlock(&file).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"hello");
    drop(file);
    let _ = std::fs::remove_file(&path);
}

}

mod part2_tests {
use std::task::Waker;
use task::noop_waker;

fn assert_owned(_: Waker) {}

#[test]
fn returns_owned_waker() {
    let waker: Waker = noop_waker();
    assert_owned(waker);
}

#[test]
fn wake_is_noop() {
    let waker = noop_waker();
    waker.wake_by_ref();
    waker.wake_by_ref();
}

#[test]
fn clone_is_usable() {
    let waker = noop_waker();
    let cloned = waker.clone();
    cloned.wake();
    waker.wake_by_ref();
}

#[test]
fn can_move_into_thread() {
    let waker = noop_waker();
    let handle = std::thread::spawn(move || {
        waker.wake_by_ref();
        waker.wake();
    });
    handle.join().unwrap();
}

}

mod part3_tests {
use task::Money;

#[test]
fn basic_amounts() {
    assert_eq!(format!("{}", Money::new(123)), "1.23");
    assert_eq!(format!("{}", Money::new(5)), "0.05");
    assert_eq!(format!("{}", Money::new(100)), "1.00");
    assert_eq!(format!("{}", Money::new(0)), "0.00");
    assert_eq!(format!("{}", Money::new(9)), "0.09");
    assert_eq!(format!("{}", Money::new(999)), "9.99");
}

#[test]
fn negative_amounts() {
    assert_eq!(format!("{}", Money::new(-5)), "-0.05");
    assert_eq!(format!("{}", Money::new(-123)), "-1.23");
    assert_eq!(format!("{}", Money::new(-100)), "-1.00");
}

#[test]
fn minimum_i64_does_not_overflow() {
    assert_eq!(
        format!("{}", Money::new(i64::MIN)),
        "-92,233,720,368,547,758.08"
    );
}

#[test]
fn width_and_alignment() {
    assert_eq!(format!("{:>8}", Money::new(123)), "    1.23");
    assert_eq!(format!("{:<8}", Money::new(123)), "1.23    ");
    assert_eq!(format!("{:^8}", Money::new(123)), "  1.23  ");
    assert_eq!(format!("{:^9}", Money::new(123)), "  1.23   ");
    assert_eq!(format!("{:>10}", Money::new(-123)), "     -1.23");
}

#[test]
fn fill_character() {
    assert_eq!(format!("{:*>8}", Money::new(123)), "****1.23");
    assert_eq!(format!("{:*<8}", Money::new(123)), "1.23****");
    assert_eq!(format!("{:*^8}", Money::new(123)), "**1.23**");
}

#[test]
fn sign_plus() {
    assert_eq!(format!("{:+}", Money::new(123)), "+1.23");
    assert_eq!(format!("{:+}", Money::new(0)), "+0.00");
    assert_eq!(format!("{:+}", Money::new(-123)), "-1.23");
}

#[test]
fn sign_plus_with_width() {
    assert_eq!(format!("{:+>8}", Money::new(123)), "++++1.23");
    assert_eq!(format!("{:>8}", Money::new(123)), "    1.23");
}

#[test]
fn cents_accessor() {
    assert_eq!(Money::new(42).cents(), 42);
    assert_eq!(Money::new(i64::MIN).cents(), i64::MIN);
}

#[test]
fn groups_thousands_with_commas() {
    assert_eq!(format!("{}", Money::new(100000)), "1,000.00");
    assert_eq!(format!("{}", Money::new(123456789)), "1,234,567.89");
    assert_eq!(format!("{}", Money::new(-123456789)), "-1,234,567.89");
    assert_eq!(format!("{}", Money::new(999999999)), "9,999,999.99");
}

#[test]
fn zero_fill_is_sign_aware() {
    assert_eq!(format!("{:08}", Money::new(123)), "00001.23");
    assert_eq!(format!("{:08}", Money::new(-123)), "-0001.23");
    assert_eq!(format!("{:09}", Money::new(1234)), "000012.34");
    assert_eq!(format!("{:08}", Money::new(0)), "00000.00");
}

#[test]
fn zero_fill_with_grouping() {
    assert_eq!(format!("{:015}", Money::new(123456789)), "0001,234,567.89");
    assert_eq!(format!("{:016}", Money::new(-123456789)), "-0001,234,567.89");
}

}
