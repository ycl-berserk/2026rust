//! 按 `[i32; 3]` 分块；1.88 起可以用 `slice::as_chunks` / `as_rchunks`。

pub fn chunks3(values: &[i32]) -> (&[[i32; 3]], &[i32]) {
    values.as_chunks::<3>()
}

pub fn rchunks3(values: &[i32]) -> (&[i32], &[[i32; 3]]) {
    values.as_rchunks::<3>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_from_both_ends() {
        let data = [1, 2, 3, 4, 5, 6, 7];
        assert_eq!(chunks3(&data), (&[[1, 2, 3], [4, 5, 6]], &[7][..]));
        assert_eq!(rchunks3(&data), (&[1][..], &[[2, 3, 4], [5, 6, 7]]));
    }
}
