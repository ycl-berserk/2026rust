//! 三个 1.88–1.91 的 std API 组合。

pub fn chunks3(values: &[i32]) -> (&[[i32; 3]], &[i32]) {
    values.as_chunks::<3>()
}

fn is_even(value: &mut i32) -> bool {
    *value % 2 == 0
}

pub fn drain_evens(
    values: &mut Vec<i32>,
) -> std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool> {
    values.extract_if(.., is_even)
}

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
    fn chunks() {
        let data = [1, 2, 3, 4, 5];
        assert_eq!(chunks3(&data), (&[[1, 2, 3]][..], &[4, 5][..]));
    }

    #[test]
    fn extract() {
        let mut values = vec![1, 2, 3, 4];
        let evens: Vec<i32> = drain_evens(&mut values).collect();
        assert_eq!(evens, vec![2, 4]);
        assert_eq!(values, vec![1, 3]);
    }

    #[test]
    fn disjoint() {
        let mut values = vec![1, 2, 3];
        let [a, b, c] = three_mut(&mut values, 0, 1, 2).unwrap();
        *a = 10;
        *b = 20;
        *c = 30;
        assert_eq!(values, vec![10, 20, 30]);
    }
}
