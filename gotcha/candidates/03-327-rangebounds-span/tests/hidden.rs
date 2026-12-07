use std::ops::{Bound, RangeBounds};
use task::Span;

#[test]
fn contains_and_bounds() {
    let span = Span { start: 1, end: 4 };
    assert!(span.contains(&1));
    assert!(span.contains(&3));
    assert!(!span.contains(&4));
    assert!(!span.contains(&0));

    match span.start_bound() {
        Bound::Included(value) => assert_eq!(*value, 1),
        other => panic!("unexpected start bound: {other:?}"),
    }
    match span.end_bound() {
        Bound::Excluded(value) => assert_eq!(*value, 4),
        other => panic!("unexpected end bound: {other:?}"),
    }
}

#[test]
fn empty_and_reversed() {
    let empty = Span { start: 2, end: 2 };
    assert!(!empty.contains(&2));

    let reversed = Span { start: 5, end: 1 };
    assert!(!reversed.contains(&3));
}
