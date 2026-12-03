use std::cell::RefCell;
use task::{set_two, SetError};

#[test]
fn writes_two() {
    let cell = RefCell::new(vec![1, 2, 3]);
    assert_eq!(set_two(&cell, 0, 2, 9), Ok(()));
    assert_eq!(*cell.borrow(), vec![9, 2, 9]);
}

#[test]
fn same_index_writes_once() {
    let cell = RefCell::new(vec![1, 2, 3]);
    assert_eq!(set_two(&cell, 1, 1, 9), Ok(()));
    assert_eq!(*cell.borrow(), vec![1, 9, 3]);
}

#[test]
fn out_of_bounds_does_not_modify() {
    let cell = RefCell::new(vec![1, 2, 3]);
    assert_eq!(set_two(&cell, 0, 3, 9), Err(SetError::OutOfBounds));
    assert_eq!(*cell.borrow(), vec![1, 2, 3]);
}

#[test]
fn busy_returns_error_without_panic() {
    let cell = RefCell::new(vec![1, 2, 3]);
    let _guard = cell.borrow_mut();
    assert_eq!(set_two(&cell, 0, 1, 9), Err(SetError::Busy));
}
