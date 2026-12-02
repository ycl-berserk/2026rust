//! Zero-allocation, in-place stable partition and stable sort.
//!
//! Both routines
//!   * never touch the heap (no `Vec`, `Box`, `String`, `collect`, …),
//!   * never use `unsafe`,
//!   * need only `O(1)` auxiliary memory: besides a handful of indices the only
//!     extra space is the call stack, whose depth is bounded by 64/128 for every
//!     possible slice (a slice can never be longer than `usize::MAX`), i.e. by a
//!     constant independent of `n`,
//!   * never panic, for any input slice including the empty one.

/// Stably partitions `values` in place with respect to `keep`.
///
/// After the call every element with `keep(e) == true` comes first, every
/// element with `keep(e) == false` comes last, and the relative order inside
/// both groups is exactly preserved.
///
/// # Complexity
/// `O(n log n)` work and `O(1)` extra memory (divide & conquer where each step
/// is a single rotation of already partitioned halves).
pub fn stable_partition(values: &mut [i32], keep: impl Fn(i32) -> bool) {
    partition_rec(values, &keep);
}

/// Recursively stably partitions `values` and returns the number of kept
/// elements, which is also the split point of the resulting slice.
fn partition_rec(values: &mut [i32], keep: &impl Fn(i32) -> bool) -> usize {
    let len = values.len();
    if len == 0 {
        return 0;
    }
    if len == 1 {
        return if (*keep)(values[0]) { 1 } else { 0 };
    }

    // Split in half, partition both halves, then rotate the rejected part of the
    // left half behind the kept part of the right half with a single rotation.
    //
    //   left  = [ kept_left | rejected_left ]
    //   right = [ kept_right | rejected_right ]
    //   rotate => [ kept_left | kept_right | rejected_left | rejected_right ]
    let mid = len / 2;
    let (left, right) = values.split_at_mut(mid);
    let kept_left = partition_rec(left, keep);
    let kept_right = partition_rec(right, keep);

    let block_end = mid + kept_right;
    values[kept_left..block_end].rotate(mid - kept_left);

    kept_left + kept_right
}

/// Run length below which `stable_sort` stops dividing and uses insertion sort.
const INSERTION_RUN: usize = 16;

/// Stably sorts `values` in ascending order according to `Ord`.
///
/// Equal elements keep their original relative order.  The only requirement on
/// `T` is `Ord`, no `Clone`/`Copy`/`Debug` needed.
///
/// # Complexity
/// `O(n log^2 n)` comparisons in the worst case (in-place merge), `O(1)` extra
/// memory.  Already ordered input costs only `O(n log n)`.
pub fn stable_sort<T: Ord>(values: &mut [T]) {
    merge_sort_rec(values);
}

/// In-place, top-down merge sort; both halves are sorted first, then merged
/// with [`merge_rec`].
fn merge_sort_rec<T: Ord>(values: &mut [T]) {
    let len = values.len();
    if len < 2 {
        return;
    }
    if len <= INSERTION_RUN {
        insertion_sort(values);
        return;
    }

    let mid = len / 2;
    {
        let (left, right) = values.split_at_mut(mid);
        merge_sort_rec(left);
        merge_sort_rec(right);
    }
    merge_rec(values, mid);
}

/// Merges the two sorted runs `values[..mid]` and `values[mid..]` into one
/// sorted run, in place and stably.
///
/// The trick is a rotation: the pivot is the middle of the left run, the part
/// of the right run that is smaller than the pivot is rotated in front of the
/// rest of the left run, which yields two strictly smaller merge problems.
/// `O(n log n)` time, `O(1)` extra memory.
fn merge_rec<T: Ord>(values: &mut [T], mid: usize) {
    let len = values.len();
    if mid == 0 || mid == len {
        return;
    }

    // The runs are already in order: last of left <= first of right.
    if values[mid - 1] <= values[mid] {
        return;
    }

    // Single element in the left run: rotate it into its final position.
    // `pos` is the number of right-run elements that are strictly smaller.
    if mid == 1 {
        let pos = lower_bound(&values[1..], &values[0]);
        values[..1 + pos].rotate(1);
        return;
    }

    // Pivot is the middle of the left run; `skip` right-run elements are
    // strictly smaller than the pivot and therefore belong in front of the
    // remainder of the left run.
    let split = mid / 2;
    let skip = lower_bound(&values[mid..], &values[split]);

    // [ .. split ) | [ split .. mid ) | [ mid .. mid+skip ) | [ mid+skip .. )
    //      A       |        B          |          C          |       D
    // rotate B behind C:
    //      A       |          C        |         B           |       D
    values[split..mid + skip].rotate(mid - split);

    // Merge A with C …
    merge_rec(&mut values[..split + skip], split);
    // … and B with D.
    merge_rec(&mut values[split + skip..], mid - split);
}

/// Index of the first element of the sorted slice `values` that is `>= pivot`,
/// i.e. the number of elements strictly smaller than `pivot`.
fn lower_bound<T: Ord>(values: &[T], pivot: &T) -> usize {
    let mut lo = 0;
    let mut hi = values.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if &values[mid] < pivot {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

/// Classic stable insertion sort: an element is moved left past strictly
/// greater elements only, so ties keep their order.  `O(1)` extra memory.
fn insertion_sort<T: Ord>(values: &mut [T]) {
    for i in 1..values.len() {
        let mut j = i;
        while j > 0 && values[j] < values[j - 1] {
            values.swap(j, j - 1);
            j -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn naive_partition(values: &[i32], keep: &impl Fn(i32) -> bool) -> Vec<i32> {
        let mut out = Vec::new();
        for &v in values {
            if keep(v) {
                out.push(v);
            }
        }
        for &v in values {
            if !keep(v) {
                out.push(v);
            }
        }
        out
    }

    #[test]
    fn empty_and_tiny_inputs() {
        let mut empty: [i32; 0] = [];
        stable_partition(&mut empty, |_| true);
        stable_partition(&mut empty, |_| false);
        stable_sort(&mut empty);

        let mut one = [7];
        stable_partition(&mut one, |_| true);
        assert_eq!(one, [7]);
        stable_sort(&mut one);
        assert_eq!(one, [7]);

        let mut two = [2, 1];
        stable_partition(&mut two, |x| x == 1);
        assert_eq!(two, [1, 2]);
        stable_sort(&mut two);
        assert_eq!(two, [1, 2]);
    }

    #[test]
    fn partition_is_correct_and_stable() {
        let patterns: Vec<Vec<i32>> = vec![
            Vec::new(),
            vec![3],
            vec![1, 2],
            (0..65).collect(),
            (0..65).map(|i| 64 - i).collect(),
            (0..129).map(|i| (i * 37 + 5) % 9).collect(),
        ];
        for p in &patterns {
            for &f in &[0, 1, 2] {
                let pred = move |x: i32| match f {
                    0 => true,
                    1 => false,
                    _ => x % 3 == 0,
                };
                let want = naive_partition(p, &pred);
                let mut got = p.clone();
                stable_partition(&mut got, pred);
                assert_eq!(got, want, "len {} case {}", p.len(), f);
            }
        }
    }

    #[test]
    fn sort_is_correct_and_stable() {
        let patterns: Vec<Vec<i32>> = vec![
            Vec::new(),
            vec![2],
            vec![2, 1],
            vec![1, 2, 3, 3, 2, 1],
            (0..257).map(|i| (i * 13 + 7) % 17).collect(),
            (0..257).map(|i| 256 - i).collect(),
            (0..257).map(|i| i / 5).collect(),
        ];
        for p in &patterns {
            let mut got = p.clone();
            stable_sort(&mut got);
            let mut want = p.clone();
            want.sort();
            assert_eq!(got, want);
        }
    }

    #[test]
    fn sort_keeps_equal_elements_in_order() {
        let mut got: Vec<(i32, usize)> = (0..500).map(|i| (((i * 7 + 3) % 5) as i32, i)).collect();
        let mut want = got.clone();
        stable_sort(&mut got);
        want.sort();
        assert_eq!(got, want);
    }
}
