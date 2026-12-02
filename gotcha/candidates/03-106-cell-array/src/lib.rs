//! 1.91 起 `Cell<[T; N]>` 可以零拷贝拆成 `&[Cell<T>; N]`。

use std::cell::Cell;

pub fn cells<const N: usize>(cell: &Cell<[u8; N]>) -> &[Cell<u8>; N] {
    cell.as_array_of_cells()
}

pub fn set_at<const N: usize>(cell: &Cell<[u8; N]>, index: usize, value: u8) -> bool {
    match cells(cell).get(index) {
        Some(slot) => {
            slot.set(value);
            true
        }
        None => false,
    }
}

pub fn get_all<const N: usize>(cell: &Cell<[u8; N]>) -> [u8; N] {
    cell.get()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_share_storage() {
        let cell = Cell::new([1u8, 2, 3]);
        let slots = cells(&cell);
        slots[1].set(9);
        assert_eq!(cell.get(), [1, 9, 3]);
    }

    #[test]
    fn set_at_bounds() {
        let cell = Cell::new([0u8; 4]);
        assert!(set_at(&cell, 2, 7));
        assert!(!set_at(&cell, 4, 9));
        assert_eq!(get_all(&cell), [0, 0, 7, 0]);
    }
}
