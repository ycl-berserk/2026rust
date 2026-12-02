//! 按区间惰性抽取偶数，使用 1.91 的 `Vec::extract_if(range, filter)`。

fn is_even(value: &mut i32) -> bool {
    *value % 2 == 0
}

pub fn drain_range_evens(
    values: &mut Vec<i32>,
    start: usize,
    end: usize,
) -> std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool> {
    let len = values.len();
    let start = start.min(len);
    let end = end.min(len);
    let range = if start < end { start..end } else { start..start };
    values.extract_if(range, is_even)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_touches_range() {
        let mut values = vec![1, 2, 3, 4, 5, 6, 7, 8];
        let removed: Vec<i32> = drain_range_evens(&mut values, 2, 6).collect();
        assert_eq!(removed, vec![4, 6]);
        assert_eq!(values, vec![1, 2, 3, 5, 7, 8]);
    }
}
