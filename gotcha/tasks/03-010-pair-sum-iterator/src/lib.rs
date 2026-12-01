//! 相邻两数之和的惰性迭代器（不分配、`size_hint` 精确）。

pub struct PairSum<'a> {
    values: &'a [i32],
    index: usize,
}

impl<'a> Iterator for PairSum<'a> {
    type Item = i64;

    fn next(&mut self) -> Option<i64> {
        if self.index + 1 >= self.values.len() {
            return None;
        }
        let sum = i64::from(self.values[self.index]) + i64::from(self.values[self.index + 1]);
        self.index += 2;
        Some(sum)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = (self.values.len() - self.index) / 2;
        (remaining, Some(remaining))
    }
}

impl<'a> ExactSizeIterator for PairSum<'a> {}

pub fn pair_sums(values: &[i32]) -> PairSum<'_> {
    PairSum { values, index: 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_pairs_and_ignores_odd_tail() {
        assert_eq!(pair_sums(&[1, 2, 3, 4]).collect::<Vec<_>>(), vec![3, 7]);
        assert_eq!(pair_sums(&[1, 2, 3]).collect::<Vec<_>>(), vec![3]);
        assert_eq!(pair_sums(&[]).count(), 0);
    }
}
