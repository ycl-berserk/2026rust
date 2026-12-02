use std::cell::Cell;

/// 把 `Cell<[u8; N]>` 看作 `N` 个共享同一块存储的 `Cell<u8>`。
///
/// 标准库在 `Cell<[T; N]>` 上提供了 `as_array_of_cells`，
/// 它是安全的 API：返回的切片与原 `Cell` 共用同一个底层存储。
pub fn cells<const N: usize>(cell: &Cell<[u8; N]>) -> &[Cell<u8>; N] {
    cell.as_array_of_cells()
}

/// 在下标 `index` 处写入 `value`。
/// 返回 `true` 表示写入成功；`index >= N` 时返回 `false`，不 panic。
pub fn set_at<const N: usize>(cell: &Cell<[u8; N]>, index: usize, value: u8) -> bool {
    // `.get(index)` 对数组（经自动解引用为切片）是安全的索引访问，越界返回 `None`。
    match cells(cell).get(index) {
        Some(item) => {
            item.set(value);
            true
        }
        None => false,
    }
}

/// 返回当前数组内容的拷贝。
pub fn get_all<const N: usize>(cell: &Cell<[u8; N]>) -> [u8; N] {
    // `[u8; N]: Copy` 对任意 `N` 都成立，因此 `get` 可用。
    cell.get()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_storage() {
        let c = Cell::new([1u8, 2, 3]);

        cells(&c)[1].set(9);
        assert_eq!(c.get(), [1, 9, 3]);
        assert_eq!(get_all(&c), [1, 9, 3]);

        assert!(set_at(&c, 0, 7));
        assert_eq!(c.get(), [7, 9, 3]);

        // 反向：通过 Cell 写入，元素视图立刻可见
        c.set([5, 5, 5]);
        assert_eq!(cells(&c)[2].get(), 5);
    }

    #[test]
    fn out_of_bounds_is_false() {
        let c = Cell::new([1u8, 2]);
        assert!(!set_at(&c, 2, 9));
        assert!(!set_at(&c, usize::MAX, 9));
        assert_eq!(get_all(&c), [1, 2]);
    }

    #[test]
    fn zero_len() {
        let c = Cell::new([0u8; 0]);
        assert_eq!(cells(&c).len(), 0);
        assert!(!set_at(&c, 0, 1));
        assert_eq!(get_all(&c), [0u8; 0]);
    }
}
