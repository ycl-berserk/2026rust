//! 用 1.91 的 `Vec::extract_if(range, filter)` 惰性抽取偶数。

fn is_even(value: &mut i32) -> bool {
    *value % 2 == 0
}

pub fn drain_evens(values: &mut Vec<i32>) -> std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool> {
    values.extract_if(.., is_even)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drains_all_evens() {
        let mut values = vec![1, 2, 3, 4, 5, 6];
        let collected: Vec<i32> = drain_evens(&mut values).collect();
        assert_eq!(collected, vec![2, 4, 6]);
        assert_eq!(values, vec![1, 3, 5]);
    }
}
