use std::sync::LazyLock;

pub fn peek<T, F: FnOnce() -> T>(cell: &LazyLock<T, F>) -> Option<&T> {
    LazyLock::get(cell)
}

pub fn init_mut<T, F: FnOnce() -> T>(cell: &mut LazyLock<T, F>) -> &mut T {
    LazyLock::force_mut(cell)
}
