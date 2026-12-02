//! Lazily extract the even numbers out of a `Vec<i32>`.
//!
//! [`drain_evens`] hands back the real [`std::vec::ExtractIf`] iterator, so the
//! underlying vector is only mutated as far as the iterator is driven: each
//! `next()` removes exactly one even element, and whatever is not visited
//! (unvisited evens plus every odd) stays in the vector — even when the
//! iterator is dropped early.

/// Predicate written as a free function so that it can be coerced to the
/// `fn(&mut i32) -> bool` function pointer that names the iterator type.
fn is_even(value: &mut i32) -> bool {
    // `%` is a remainder in Rust, so this is correct for negatives as well
    // (e.g. `-4 % 2 == 0`, `-3 % 2 == -1`), and `i32::MIN` is even too.
    *value % 2 == 0
}

/// Lazily removes the even numbers from `values`, yielding them in order.
///
/// * Every `next()` removes exactly one even element from `values` and returns it.
/// * Odd elements are never removed.
/// * Elements that were never visited remain in `values`, even if the iterator
///   is dropped before being exhausted.
pub fn drain_evens(values: &mut Vec<i32>) -> std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool> {
    // `is_even as fn(&mut i32) -> bool` is a real function pointer, so the
    // iterator type is nameable instead of being a unique closure type.
    values.extract_if(.., is_even as fn(&mut i32) -> bool)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_input() {
        let mut v = vec![1, 2, 3, 4, 5];
        let evens: Vec<i32> = drain_evens(&mut v).collect();
        assert_eq!(evens, vec![2, 4]);
        assert_eq!(v, vec![1, 3, 5]);
    }

    #[test]
    fn one_removal_per_next() {
        let mut v = vec![1, 2, 3, 4, 5];
        let mut got = Vec::new();
        {
            let mut it = drain_evens(&mut v);
            got.push(it.next().unwrap()); // 2
            got.push(it.next().unwrap()); // 4
            assert_eq!(it.next(), None);
        }
        assert_eq!(got, vec![2, 4]);
        assert_eq!(v, vec![1, 3, 5]);
    }

    #[test]
    fn early_drop_keeps_unvisited_evens() {
        let mut v = vec![2, 3, 4, 5];
        {
            let mut it = drain_evens(&mut v);
            assert_eq!(it.next(), Some(2));
            // iterator dropped here while 4 has not been visited yet
        }
        assert_eq!(v, vec![3, 4, 5]);
    }

    #[test]
    fn empty_vec() {
        let mut v: Vec<i32> = Vec::new();
        assert_eq!(drain_evens(&mut v).count(), 0);
        assert!(v.is_empty());
    }

    #[test]
    fn no_evens() {
        let mut v = vec![1, 3, 5];
        let evens: Vec<i32> = drain_evens(&mut v).collect();
        assert!(evens.is_empty());
        assert_eq!(v, vec![1, 3, 5]);
    }

    #[test]
    fn all_evens() {
        let mut v = vec![2, 4, 6];
        let evens: Vec<i32> = drain_evens(&mut v).collect();
        assert_eq!(evens, vec![2, 4, 6]);
        assert!(v.is_empty());
    }

    #[test]
    fn negatives_and_zero() {
        let mut v = vec![-3, -2, -1, 0, 1];
        let evens: Vec<i32> = drain_evens(&mut v).collect();
        assert_eq!(evens, vec![-2, 0]);
        assert_eq!(v, vec![-3, -1, 1]);
    }
}
