//! 零分配的稳定划分与稳定排序。

pub fn stable_partition(values: &mut [i32], keep: impl Fn(i32) -> bool) {
    let mut write = 0;
    for read in 0..values.len() {
        if keep(values[read]) {
            values[write..=read].rotate_right(1);
            write += 1;
        }
    }
}

pub fn stable_sort<T: Ord>(values: &mut [T]) {
    // 插入排序：原地、稳定、零分配。
    for index in 1..values.len() {
        let mut cursor = index;
        while cursor > 0 && values[cursor] < values[cursor - 1] {
            values.swap(cursor, cursor - 1);
            cursor -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partition_is_stable() {
        let mut values = [1, 2, 3, 4, 5, 6];
        stable_partition(&mut values, |value| value % 2 == 0);
        assert_eq!(values, [2, 4, 6, 1, 3, 5]);
    }

    #[test]
    fn sort_is_stable_and_ascending() {
        let mut values = [3, 1, 2, 1, 3, 2];
        stable_sort(&mut values);
        assert_eq!(values, [1, 1, 2, 2, 3, 3]);
    }
}
