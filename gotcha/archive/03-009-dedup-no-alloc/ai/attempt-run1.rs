//! Stable, in-place, zero-allocation deduplication.

/// Removes every value that already occurred earlier in the vector, keeping
/// only the **first** occurrence of each distinct value.
///
/// The relative order of the surviving elements is unchanged.
///
/// Guarantees:
///
/// * `T` is required to implement `PartialEq` and nothing else
///   (no `Clone`, `Copy`, `Debug`, `Hash`, `Ord`, `Default`, …).
/// * **No heap allocation** happens anywhere in the call: no buffer is ever
///   requested, grown or shrunk, and `values.capacity()` is identical before
///   and after the call.
/// * The function never panics by itself (every index used is provably in
///   bounds and no arithmetic can overflow).
/// * No `unsafe` code, standard library only.
///
/// Complexity: `O(n · k)` equality checks and `O(n)` element swaps, where `k`
/// is the number of kept values. With only `PartialEq` available and with no
/// auxiliary memory allowed, a quadratic worst case is unavoidable.
///
/// # Examples
///
/// ```
/// let mut v = vec![3, 1, 2, 1, 3, 4, 2];
/// // (or: `dedup_stable(&mut v)` in the same crate)
/// ```
pub fn dedup_stable<T: PartialEq>(values: &mut Vec<T>) {
    let len = values.len();

    // Invariant maintained by the loop:
    //
    //   * `values[..kept]`      : the kept elements, in their original order;
    //   * `values[kept..read]`  : already inspected duplicates — garbage that
    //                             may be overwritten or dropped;
    //   * `values[read..len]`   : elements not inspected yet.
    //
    // When `values[read]` is a new value, it is swapped into position `kept`
    // and the garbage that used to live there lands at index `read`, which is
    // skipped from then on.  Therefore kept elements never move again after
    // they have been placed → their relative order is preserved, and no
    // shifting / allocation is ever needed.
    let mut kept = 0usize;
    let mut read = 0usize;

    while read < len {
        // Has `values[read]` already been kept?
        let mut seen = false;
        let mut probe = 0usize;
        while probe < kept {
            // Two shared reborrows of `values`; plain comparisons, no allocation.
            if values[probe] == values[read] {
                seen = true;
                break;
            }
            probe += 1;
        }

        if !seen {
            if kept != read {
                // Swap is `O(1)`, allocation-free, panic-free for in-bounds indices.
                values.swap(kept, read);
            }
            kept += 1;
        }

        read += 1;
    }

    // Drop the trailing garbage. `truncate` never allocates and never grows
    // the vector, so the capacity is left untouched.
    values.truncate(kept);
}

#[cfg(test)]
mod tests {
    use super::dedup_stable;

    #[derive(PartialEq, Debug)]
    struct OnlyPartialEq(u32);

    #[test]
    fn keeps_first_occurrences_in_order() {
        let mut v = vec![3, 1, 2, 1, 3, 4, 2, 5, 3];
        dedup_stable(&mut v);
        assert_eq!(v, vec![3, 1, 2, 4, 5]);
    }

    #[test]
    fn empty_and_uniform_inputs() {
        let mut empty: Vec<i32> = Vec::new();
        dedup_stable(&mut empty);
        assert!(empty.is_empty());

        let mut same = vec![7, 7, 7, 7];
        dedup_stable(&mut same);
        assert_eq!(same, vec![7]);
    }

    #[test]
    fn works_with_only_partial_eq() {
        let mut v = vec![OnlyPartialEq(1), OnlyPartialEq(2), OnlyPartialEq(1)];
        dedup_stable(&mut v);
        assert_eq!(v, vec![OnlyPartialEq(1), OnlyPartialEq(2)]);
    }

    #[test]
    fn capacity_is_preserved() {
        let mut v: Vec<u32> = Vec::with_capacity(16);
        v.extend_from_slice(&[1, 2, 2, 3, 1, 3, 4]);
        let cap = v.capacity();
        dedup_stable(&mut v);
        assert_eq!(v.capacity(), cap);
        assert_eq!(v, vec![1, 2, 3, 4]);
    }
}
