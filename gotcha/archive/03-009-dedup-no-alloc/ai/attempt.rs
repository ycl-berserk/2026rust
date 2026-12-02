//! Zero-allocation, order-preserving deduplication.

/// Removes every duplicate value from `values`, keeping only the **first**
/// occurrence of each distinct value.
///
/// # Guarantees
///
/// * The relative order of the retained elements is unchanged: this is a
///   *stable* dedup, not an adjacent-only dedup.
/// * `T` is only required to implement `PartialEq`. No `Clone`, `Copy`,
///   `Debug`, `Hash`, `Ord` or `Default` bounds.
/// * The call performs **no heap allocation**; `values.capacity()` is
///   identical before and after the call.
/// * No `unsafe`, no panics: the only indexed accesses are provably in
///   bounds, and `truncate` never reallocates.
///
/// # Complexity
///
/// `O(n^2)` equality checks in the worst case, `O(1)` extra space. With
/// nothing but `PartialEq` and no scratch storage, pairwise comparison is
/// the best that can be achieved.
pub fn dedup_stable<T: PartialEq>(values: &mut Vec<T>) {
    let len = values.len();

    // Elements kept so far always occupy `values[..kept]` and appear in their
    // original relative order.
    let mut kept = 0usize;

    for i in 0..len {
        // Is `values[i]` equal to one of the elements already kept?
        let candidate = &values[i];
        let mut duplicate = false;
        for seen in values[..kept].iter() {
            if seen == candidate {
                duplicate = true;
                break;
            }
        }

        if !duplicate {
            if i != kept {
                // `values[kept]` currently holds an element that has already
                // been rejected; swap the new keeper into that slot. The
                // rejected element is parked in the discard area and is
                // removed by the final `truncate`, so kept elements never
                // move relative to one another.
                values.swap(kept, i);
            }
            kept += 1;
        }
    }

    // Drop the discarded tail in place; `truncate` never reallocates.
    values.truncate(kept);
}

#[cfg(test)]
mod tests {
    use super::dedup_stable;

    #[test]
    fn keeps_first_occurrence_in_order() {
        let mut v = vec![3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5];
        let cap = v.capacity();
        dedup_stable(&mut v);
        assert_eq!(v, vec![3, 1, 4, 5, 9, 2, 6]);
        assert_eq!(v.capacity(), cap);
    }

    #[test]
    fn empty_unique_and_all_equal() {
        let mut empty: Vec<u8> = Vec::new();
        let cap = empty.capacity();
        dedup_stable(&mut empty);
        assert!(empty.is_empty());
        assert_eq!(empty.capacity(), cap);

        let mut same = vec![7, 7, 7, 7];
        let cap = same.capacity();
        dedup_stable(&mut same);
        assert_eq!(same, vec![7]);
        assert_eq!(same.capacity(), cap);

        let mut unique = vec![1, 2, 3, 4];
        let cap = unique.capacity();
        dedup_stable(&mut unique);
        assert_eq!(unique, vec![1, 2, 3, 4]);
        assert_eq!(unique.capacity(), cap);
    }

    #[test]
    fn needs_only_partial_eq() {
        // Not Clone, Copy, Debug, Hash, Ord or Default.
        struct Only(u8);
        impl PartialEq for Only {
            fn eq(&self, other: &Only) -> bool {
                self.0 == other.0
            }
        }

        let mut v = vec![Only(1), Only(2), Only(1), Only(3), Only(2)];
        let cap = v.capacity();
        dedup_stable(&mut v);
        assert_eq!(v.len(), 3);
        assert_eq!(v.capacity(), cap);
    }
}
