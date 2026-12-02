//! Stable (order-preserving) deduplication that only needs `T: PartialEq`.

/// Removes every duplicate element from `values`, keeping only the **first**
/// occurrence of each distinct value. The relative order of the surviving
/// elements is unchanged.
///
/// Guarantees:
///
/// * `T` is required to implement **only** `PartialEq` — no `Clone`, `Copy`,
///   `Debug`, `Hash`, `Ord`, `Default` or any other bound.
/// * The call performs **no heap allocation**: it only uses `split_at_mut`,
///   slice iterators and `Vec::remove`, none of which allocate.
///   `values.capacity()` is identical before and after the call.
/// * Standard library only, no `unsafe`, and nothing can panic: every index is
///   strictly smaller than the current length when it is used.
///
/// Cost: `O(n²)` equality checks and `O(n²)` element moves in the worst case,
/// with `O(1)` extra memory — the unavoidable price of "only `PartialEq`,
/// no allocation".
pub fn dedup_stable<T: PartialEq>(values: &mut Vec<T>) {
    // Invariant at the top of each iteration:
    //   `values[..keep]` = distinct elements seen so far, in original order;
    //   `values[keep..]` = elements not processed yet, in original order.
    // Therefore `keep` is both the length of the kept prefix and the index of
    // the next candidate.
    let mut keep = 0;

    while keep < values.len() {
        let duplicate = {
            // Split so the kept prefix and the candidate can be borrowed at the
            // same time. `keep <= values.len()`, so this cannot panic; `rest` is
            // non-empty thanks to the loop condition.
            let (seen, rest) = values.split_at_mut(keep);
            match rest.first() {
                Some(current) => seen.iter().any(|previous| previous == current),
                None => false,
            }
        };

        if duplicate {
            // Shift-remove: the tail moves left by one slot, capacity untouched.
            drop(values.remove(keep));
        } else {
            keep += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::dedup_stable;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn empty_vec_stays_empty() {
        let mut v: Vec<i32> = Vec::new();
        dedup_stable(&mut v);
        assert!(v.is_empty());
        assert_eq!(v.capacity(), 0);
    }

    #[test]
    fn keeps_first_occurrence_and_relative_order() {
        let mut v = vec![1, 2, 1, 3, 2, 1, 4, 3];
        dedup_stable(&mut v);
        assert_eq!(v, vec![1, 2, 3, 4]);
    }

    #[test]
    fn no_duplicates_leaves_vec_untouched() {
        let mut v = vec![5, 4, 3, 2, 1];
        let cap = v.capacity();
        dedup_stable(&mut v);
        assert_eq!(v, vec![5, 4, 3, 2, 1]);
        assert_eq!(v.capacity(), cap);
    }

    #[test]
    fn all_equal_collapses_to_single_first_value() {
        let mut v = vec![7, 7, 7, 7];
        let cap = v.capacity();
        dedup_stable(&mut v);
        assert_eq!(v, vec![7]);
        assert_eq!(v.capacity(), cap);
    }

    #[test]
    fn capacity_is_preserved() {
        let mut v = Vec::with_capacity(32);
        v.extend_from_slice(&[1, 1, 2, 2, 2, 3, 1, 2, 3, 3]);
        let cap = v.capacity();
        dedup_stable(&mut v);
        assert_eq!(v, vec![1, 2, 3]);
        assert_eq!(v.capacity(), cap);
    }

    /// A type with nothing but `PartialEq`: proves the bound is minimal.
    struct Minimal {
        key: i32,
        tag: u32,
    }

    impl PartialEq for Minimal {
        fn eq(&self, other: &Self) -> bool {
            self.key == other.key
        }
    }

    #[test]
    fn works_with_partial_eq_only_type() {
        let mut v = vec![
            Minimal { key: 1, tag: 10 },
            Minimal { key: 2, tag: 20 },
            Minimal { key: 1, tag: 30 },
            Minimal { key: 3, tag: 40 },
            Minimal { key: 2, tag: 50 },
        ];
        dedup_stable(&mut v);

        let keys: Vec<i32> = v.iter().map(|m| m.key).collect();
        let tags: Vec<u32> = v.iter().map(|m| m.tag).collect();
        assert_eq!(keys, vec![1, 2, 3]);
        assert_eq!(tags, vec![10, 20, 40]); // the first occurrences survive
    }

    struct Tracked {
        key: i32,
        drops: Rc<Cell<usize>>,
    }

    impl PartialEq for Tracked {
        fn eq(&self, other: &Self) -> bool {
            self.key == other.key
        }
    }

    impl Drop for Tracked {
        fn drop(&mut self) {
            self.drops.set(self.drops.get() + 1);
        }
    }

    #[test]
    fn every_value_is_dropped_exactly_once() {
        let drops = Rc::new(Cell::new(0));
        // keys: 0, 0, 1, 1, 2  ->  keep 0, 1, 2
        let mut v: Vec<Tracked> = (0..5)
            .map(|i| Tracked {
                key: i / 2,
                drops: drops.clone(),
            })
            .collect();

        dedup_stable(&mut v);
        assert_eq!(v.len(), 3);
        assert_eq!(drops.get(), 2); // the two rejected duplicates

        drop(v);
        assert_eq!(drops.get(), 5); // nothing leaked, nothing dropped twice
    }
}
