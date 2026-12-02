use std::time::Duration;
use task::{hours, mins};

const H: Duration = hours(2);
const M: Duration = mins(3);

#[test]
fn const_context() {
    assert_eq!(H.as_secs(), 7_200);
    assert_eq!(M.as_secs(), 180);
}

#[test]
fn values() {
    assert_eq!(hours(0).as_secs(), 0);
    assert_eq!(hours(1).as_secs(), 3_600);
    assert_eq!(mins(0).as_secs(), 0);
    assert_eq!(mins(90).as_secs(), 5_400);
    assert_eq!(hours(2).subsec_nanos(), 0);
}

#[test]
#[should_panic]
fn hours_overflow_panics() {
    let _ = hours(u64::MAX);
}

#[test]
#[should_panic]
fn mins_overflow_panics() {
    let _ = mins(u64::MAX);
}
