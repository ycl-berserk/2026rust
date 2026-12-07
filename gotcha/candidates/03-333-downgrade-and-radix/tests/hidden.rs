use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::RwLock;
use task::{recover_and_downgrade, Flags};

struct State(u32);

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
}

#[test]
fn all_radix_formats() {
    assert_eq!(format!("{}", Flags(10)), "10");
    assert_eq!(format!("{:b}", Flags(10)), "1010");
    assert_eq!(format!("{:o}", Flags(10)), "12");
    assert_eq!(format!("{:x}", Flags(10)), "a");
    assert_eq!(format!("{:X}", Flags(10)), "A");
    assert_eq!(format!("{:08b}", Flags(10)), "00001010");
    assert_eq!(format!("{:>8}", Flags(10)), "      10");
}
