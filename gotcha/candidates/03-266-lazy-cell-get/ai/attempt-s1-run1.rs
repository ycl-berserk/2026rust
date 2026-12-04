use std::cell::LazyCell;

pub fn peek<T, F: FnOnce() -> T>(cell: &LazyCell<T, F>) -> Option<&T> {
    LazyCell::get(cell)
}

pub fn init_mut<T, F: FnOnce() -> T>(cell: &mut LazyCell<T, F>) -> &mut T {
    LazyCell::force_mut(cell)
}
