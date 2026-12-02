//! 使用 `slice::get_disjoint_mut` 返回三个不相交的 `&mut`。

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
    fn distinct_indices() {
        let mut values = vec![1, 2, 3];
        let [x, y, z] = three_mut(&mut values, 0, 1, 2).unwrap();
        *x = 10;
        *y = 20;
        *z = 30;
        assert_eq!(values, vec![10, 20, 30]);
    }
}
