//! 1.86 起 `slice::get_disjoint_mut` 可以一次性拿到多个不相交的 `&mut`。

pub fn three_mut<T>(
    values: &mut [T],
    a: usize,
    b: usize,
    c: usize,
) -> Result<[&mut T; 3], std::slice::GetDisjointMutError> {
    values.get_disjoint_mut([a, b, c])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutates_three_distinct_positions() {
        let mut values = vec![10, 20, 30, 40];
        {
            let [first, second, third] = three_mut(&mut values, 0, 2, 3).unwrap();
            *first = 1;
            *second = 3;
            *third = 4;
        }
        assert_eq!(values, vec![1, 20, 3, 4]);
    }

    #[test]
    fn rejects_duplicates_and_out_of_bounds() {
        let mut values = vec![1, 2, 3];
        assert!(three_mut(&mut values, 0, 0, 1).is_err());
        assert!(three_mut(&mut values, 0, 1, 1).is_err());
        assert!(three_mut(&mut values, 0, 1, 3).is_err());
        assert!(three_mut(&mut values, 3, 4, 5).is_err());
    }
}

