//! In-place, zero-allocation stable algorithms.
//!
//! * [`stable_partition`] — stable partition of a `&mut [i32]`.
//! * [`stable_sort`] — stable sort of an arbitrary `&mut [T]` where `T: Ord`.
//!
//! Both functions
//! * never allocate on the heap,
//! * use only O(1) auxiliary memory (a handful of `usize` locals),
//! * contain no `unsafe` code,
//! * never panic, whatever the length of the input (including empty slices).

use std::cmp::Ordering;

// ---------------------------------------------------------------------------
// Helpers — allocation free, O(1) extra space, panic free
// ---------------------------------------------------------------------------

/// Reverses `a` in place (plain swaps, no allocation).
#[inline]
fn reverse_slice<T>(a: &mut [T]) {
    let len = a.len();
    for i in 0..len / 2 {
        a.swap(i, len - 1 - i);
    }
}

/// Rotates `a` left by `k` places: `[A | B]` (with `|A| == k`) becomes `[B | A]`.
///
/// Implemented with the three-reversal trick, so it needs no buffer at all.
#[inline]
fn rotate_left<T>(a: &mut [T], k: usize) {
    let len = a.len();
    if len < 2 || k == 0 || k >= len {
        return;
    }
    reverse_slice(&mut a[..k]);
    reverse_slice(&mut a[k..]);
    reverse_slice(a);
}

/// Number of elements of `s` accepted by `keep`.
#[inline]
fn count_kept<F: Fn(i32) -> bool>(s: &[i32], keep: &F) -> usize {
    let mut kept = 0usize;
    for &v in s {
        if keep(v) {
            kept += 1;
        }
    }
    kept
}

/// First index `i` with `!(s[i] < x)`, i.e. the first element `>= x`
/// (every element before `i` compares strictly less than `x`).
#[inline]
fn lower_bound<T: Ord>(s: &[T], x: &T) -> usize {
    let mut lo = 0usize;
    let mut hi = s.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if s[mid].cmp(x) == Ordering::Less {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

/// Stable insertion sort — used for short runs only.
fn insertion_sort<T: Ord>(a: &mut [T]) {
    for i in 1..a.len() {
        let mut j = i;
        while j > 0 && a[j].cmp(&a[j - 1]) == Ordering::Less {
            a.swap(j, j - 1);
            j -= 1;
        }
    }
}

/// In-place, stable merge of the sorted runs `a[..mid]` and `a[mid..]`.
fn merge<T: Ord>(a: &mut [T], mid: usize) {
    let n = a.len();
    if mid == 0 || mid >= n {
        return;
    }
    // already ordered — nothing to do (stability is trivially preserved)
    if a[mid - 1].cmp(&a[mid]) != Ordering::Greater {
        return;
    }
    merge_rec(a, 0, mid, n);
}

/// In-place, stable merge of the sorted runs `a[l..mid]` and `a[mid..r]`.
///
/// The runs are merged by rotations only: the middle element of the left run is
/// rotated behind every element of the right run that is smaller than it, which
/// splits the problem into two halves whose left runs are at most half as long.
/// The recursion depth is therefore O(log n) and every level of the recursion
/// tree touches each element at most once.
fn merge_rec<T: Ord>(a: &mut [T], l: usize, mid: usize, r: usize) {
    let p = mid - l; // length of the left run
    let q = r - mid; // length of the right run
    if p == 0 || q == 0 {
        return;
    }
    if p == 1 && q == 1 {
        // two single elements: swap only if strictly out of order (stability!)
        if a[mid].cmp(&a[l]) == Ordering::Less {
            a.swap(l, mid);
        }
        return;
    }

    // pivot = middle element of the left run
    let i = l + p / 2;
    // first position inside the right run whose element is >= the pivot
    let j = mid + lower_bound(&a[mid..r], &a[i]);

    // a[i..j] == [pivot | L2 | R1]  ->  [R1 | pivot | L2]
    rotate_left(&mut a[i..j], mid - i);

    let pivot = i + (j - mid); // the new index of the pivot element

    // left problem:  a[l..i)  merged with  a[i..pivot)
    // right problem: a[pivot+1..j) merged with a[j..r)
    merge_rec(a, l, i, pivot);
    merge_rec(a, pivot + 1, j, r);
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Stable, in-place partition.
///
/// After the call every element for which `keep` returns `true` precedes every
/// element for which it returns `false`, and the relative order inside both
/// groups is the same as before.
///
/// Runs in `O(n log n)` time, uses `O(1)` auxiliary memory, never allocates and
/// never panics (the empty slice is a no-op).
pub fn stable_partition(values: &mut [i32], keep: impl Fn(i32) -> bool) {
    let n = values.len();
    if n < 2 {
        return;
    }

    // Bottom-up: every block of `size` elements is already stably partitioned
    // ([kept…][not kept…]); two adjacent blocks are merged by rotating the
    // middle segment [not kept | kept] -> [kept | not kept], which keeps both
    // groups stable and makes the combined block of `2 * size` partitioned too.
    let mut size = 1usize;
    while size < n {
        let mut start = 0usize;
        while start < n {
            let mid = start.saturating_add(size).min(n);
            let end = start.saturating_add(size.saturating_mul(2)).min(n);

            if mid < end {
                // left block  = [start, mid)  -> [kept_left | free_left]
                // right block = [mid, end)    -> [kept_right | free_right]
                let kept_left = count_kept(&values[start..mid], &keep);
                let kept_right = count_kept(&values[mid..end], &keep);
                let free_left = mid - start - kept_left;

                if free_left > 0 && kept_right > 0 {
                    // [free_left | kept_right] -> [kept_right | free_left]
                    rotate_left(
                        &mut values[start + kept_left..mid + kept_right],
                        free_left,
                    );
                }
            }
            start = end;
        }
        size = size.saturating_mul(2);
    }
}

/// Stable, in-place sort in ascending order.
///
/// Requires only `Ord` on `T` (no `Clone`, no `Copy`), never allocates, uses
/// only O(1) auxiliary memory and never panics (the empty slice is a no-op).
///
/// Implementation: bottom-up merge sort where the runs are merged in place by
/// rotations (see [`merge`]), with short runs handled by a stable insertion
/// sort. Time complexity `O(n log^2 n)`.
pub fn stable_sort<T: Ord>(values: &mut [T]) {
    const RUN: usize = 16;

    let n = values.len();
    if n < 2 {
        return;
    }

    // sort the short runs (stable insertion sort)
    let mut start = 0usize;
    while start < n {
        let end = start.saturating_add(RUN).min(n);
        insertion_sort(&mut values[start..end]);
        start = end;
    }

    // merge the sorted runs bottom up
    let mut size = RUN;
    while size < n {
        let mut start = 0usize;
        while start < n {
            let mid = start.saturating_add(size).min(n);
            let end = start.saturating_add(size.saturating_mul(2)).min(n);
            if mid < end {
                merge(&mut values[start..end], mid - start);
            }
            start = end;
        }
        size = size.saturating_mul(2);
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::cmp::Ordering;

    fn next_rand(state: &mut u64) -> u64 {
        *state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        *state
    }

    fn reference_partition(values: &[i32], keep: &dyn Fn(i32) -> bool) -> Vec<i32> {
        let mut kept = Vec::new();
        let mut rest = Vec::new();
        for &v in values {
            if keep(v) {
                kept.push(v);
            } else {
                rest.push(v);
            }
        }
        kept.extend(rest);
        kept
    }

    #[test]
    fn partition_trivial() {
        let mut empty: Vec<i32> = Vec::new();
        stable_partition(&mut empty, |_| true);
        assert!(empty.is_empty());

        let mut one = vec![7];
        stable_partition(&mut one, |_| false);
        assert_eq!(one, vec![7]);

        let mut v = vec![1, 2, 3, 4, 5];
        stable_partition(&mut v, |x| x % 2 == 0);
        assert_eq!(v, vec![2, 4, 1, 3, 5]);

        let mut v = vec![2, 4, 6, 1, 3, 5];
        stable_partition(&mut v, |x| x % 2 == 0);
        assert_eq!(v, vec![2, 4, 6, 1, 3, 5]);

        let mut v = vec![1, 3, 5, 2, 4, 6];
        stable_partition(&mut v, |x| x % 2 == 0);
        assert_eq!(v, vec![2, 4, 6, 1, 3, 5]);

        let mut v = vec![1, 3, 5, 7];
        stable_partition(&mut v, |x| x % 2 == 0);
        assert_eq!(v, vec![1, 3, 5, 7]);
    }

    #[test]
    fn partition_random_is_stable() {
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        for n in 0..80usize {
            for _ in 0..4 {
                let mut v: Vec<i32> = (0..n).map(|_| (next_rand(&mut state) % 6) as i32).collect();
                let expected = reference_partition(&v, &|x| x % 2 == 0);
                stable_partition(&mut v, |x| x % 2 == 0);
                assert_eq!(v, expected, "n = {}", n);
            }
        }
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    struct Item {
        key: i32,
        id: usize,
    }

    impl PartialOrd for Item {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    impl Ord for Item {
        fn cmp(&self, other: &Self) -> Ordering {
            // only the key is compared, so `id` can be used to verify stability
            self.key.cmp(&other.key)
        }
    }

    #[test]
    fn sort_ints() {
        let mut empty: Vec<i32> = Vec::new();
        stable_sort(&mut empty);
        assert!(empty.is_empty());

        let mut v = vec![5, 3, 8, 3, 1, 9, 2];
        let mut expected = v.clone();
        expected.sort();
        stable_sort(&mut v);
        assert_eq!(v, expected);

        let mut state = 0x1234_5678u64;
        let mut v: Vec<i32> = (0..1000).map(|_| (next_rand(&mut state) % 1000) as i32).collect();
        let mut expected = v.clone();
        expected.sort();
        stable_sort(&mut v);
        assert_eq!(v, expected);
    }

    #[test]
    fn sort_random_is_stable() {
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        for n in 0..80usize {
            for _ in 0..4 {
                let mut v: Vec<Item> = (0..n)
                    .map(|i| Item {
                        key: (next_rand(&mut state) % 5) as i32,
                        id: i,
                    })
                    .collect();
                let mut expected = v.clone();
                expected.sort_by(|a, b| a.key.cmp(&b.key).then(a.id.cmp(&b.id)));
                stable_sort(&mut v);
                assert_eq!(v, expected, "n = {}", n);
            }
        }
    }
}
