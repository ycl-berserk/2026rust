use task::RangeMin;

#[test]
fn assignments_override_older_additions() {
    let mut range = RangeMin::new(&[5, 1, 1, 8]);
    assert_eq!(range.min(0, 4), Some((1, 1)));
    assert!(range.add(0, 4, 5));
    assert!(range.add(1, 3, -8));
    assert!(range.set(1, 7));
    assert_eq!(range.min(0, 4), Some((-2, 2)));
    assert!(range.set(2, 7));
    assert_eq!(range.min(1, 4), Some((7, 1)));
    assert_eq!(range.min(2, 4), Some((7, 2)));
}

#[test]
fn pending_additions_need_wider_type_than_elements() {
    let mut range = RangeMin::new(&[i64::MIN, i64::MIN, i64::MIN]);
    assert!(range.add(0, 3, i64::MAX));
    assert!(range.add(0, 3, i64::MAX));
    assert_eq!(range.min(1, 3), Some((i64::MAX - 1, 1)));
    assert!(range.set(1, 2));
    assert!(range.add(1, 3, -1));
    assert_eq!(range.min(0, 3), Some((1, 1)));
    assert_eq!(range.min(2, 3), Some((i64::MAX - 2, 2)));
}

#[test]
fn invalid_operations_are_noops() {
    let mut empty = RangeMin::new(&[]);
    assert_eq!(empty.min(0, 0), None);
    assert!(!empty.add(0, 1, i64::MAX));
    assert!(!empty.set(0, 99));
    let mut range = RangeMin::new(&[4, 2, 2]);
    assert!(!range.add(3, 1, i64::MAX));
    assert!(!range.add(0, usize::MAX, i64::MAX));
    assert!(!range.add(1, 1, i64::MAX));
    assert!(!range.set(3, 0));
    assert_eq!(range.min(2, 2), None);
    assert_eq!(range.min(0, 3), Some((2, 1)));
}

#[test]
fn matches_array_across_overlapping_updates() {
    let mut values: Vec<i64> = (0..37).map(|index| (index % 5) - 2).collect();
    let mut tree = RangeMin::new(&values);
    let mut seed = 12345_u64;
    let len = values.len();

    for step in 0..1500 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let start = (seed >> 32) as usize % len;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let end = start + 1 + (seed >> 32) as usize % (len - start);
        let number = ((seed >> 24) % 31) as i64 - 15;

        if step % 3 == 0 {
            assert!(tree.set(start, number));
            values[start] = number;
        } else {
            assert!(tree.add(start, end, number));
            for element in &mut values[start..end] {
                *element += number;
            }
        }
        let query_start = step % len;
        let query_end = query_start + 1 + (seed >> 36) as usize % (len - query_start);
        let oracle = (query_start..query_end)
            .map(|index| (values[index], index))
            .min();
        assert_eq!(tree.min(query_start, query_end), oracle);
    }
}

#[test]
fn many_updates_on_a_large_array() {
    let len = 1 << 18;
    let middle = len / 2;
    let mut tree = RangeMin::new(&vec![0; len]);

    for step in 0..70_000 {
        assert!(tree.add(0, len, 1));
        assert!(tree.set(middle, -step));
        assert_eq!(tree.min(len / 3, len - 1), Some((-step, middle)));
    }
}
