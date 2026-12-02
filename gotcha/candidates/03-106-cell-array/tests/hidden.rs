use std::cell::Cell;
use task::{cells, get_all, set_at};

#[test]
fn slots_share_the_underlying_array() {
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
fn set_at_writes_in_bounds_and_rejects_out_of_bounds() {
    let cell = Cell::new([0u8; 4]);

    assert!(set_at(&cell, 0, 11));
    assert!(set_at(&cell, 3, 44));
    assert!(!set_at(&cell, 4, 99));
    assert!(!set_at(&cell, usize::MAX, 99));

    assert_eq!(get_all(&cell), [11, 0, 0, 44]);
}

#[test]
fn zero_length_array() {
    let cell = Cell::new([0u8; 0]);
    let slots = cells(&cell);
    assert_eq!(slots.len(), 0);
    assert!(!set_at(&cell, 0, 1));
    assert_eq!(get_all(&cell), [0u8; 0]);
}

#[test]
fn single_element() {
    let cell = Cell::new([5u8]);
    assert_eq!(cells(&cell)[0].get(), 5);
    assert!(set_at(&cell, 0, 9));
    assert_eq!(get_all(&cell), [9]);
}

#[test]
fn larger_array() {
    let mut initial = [0u8; 32];
    for (index, slot) in initial.iter_mut().enumerate() {
        *slot = index as u8;
    }
    let cell = Cell::new(initial);

    let slots = cells(&cell);
    for (index, slot) in slots.iter().enumerate() {
        assert_eq!(slot.get(), index as u8);
    }

    for index in 0..32 {
        assert!(set_at(&cell, index, 255 - index as u8));
    }
    let values = get_all(&cell);
    for index in 0..32 {
        assert_eq!(values[index], 255 - index as u8);
    }
}
