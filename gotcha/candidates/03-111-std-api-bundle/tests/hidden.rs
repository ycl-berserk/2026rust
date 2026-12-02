use task::{chunks3, drain_evens, three_mut};

#[test]
fn chunks3_empty_and_short() {
    let empty: [i32; 0] = [];
    assert_eq!(chunks3(&empty), (&[][..], &[][..]));
    assert_eq!(chunks3(&[1]), (&[][..], &[1][..]));
    assert_eq!(chunks3(&[1, 2]), (&[][..], &[1, 2][..]));
}

#[test]
fn chunks3_exact_and_remainder() {
    let data = [1, 2, 3, 4, 5, 6];
    assert_eq!(chunks3(&data), (&[[1, 2, 3], [4, 5, 6]][..], &[][..]));

    let data = [1, 2, 3, 4, 5, 6, 7];
    assert_eq!(chunks3(&data), (&[[1, 2, 3], [4, 5, 6]][..], &[7][..]));
}

#[test]
fn chunks3_all_lengths() {
    let all: Vec<i32> = (0..10).collect();
    for length in 0..=10 {
        let data = &all[..length];
        let (chunks, remainder) = chunks3(data);
        assert_eq!(chunks.len(), length / 3);
        assert_eq!(remainder.len(), length % 3);
        let mut rebuilt: Vec<i32> = chunks.iter().flatten().copied().collect();
        rebuilt.extend_from_slice(remainder);
        assert_eq!(rebuilt, data);
    }
}

#[test]
fn drain_evens_full() {
    let mut values = vec![1, 2, 3, 4, 5, 6];
    let evens: Vec<i32> = drain_evens(&mut values).collect();
    assert_eq!(evens, vec![2, 4, 6]);
    assert_eq!(values, vec![1, 3, 5]);
}

#[test]
fn drain_evens_empty_and_no_matches() {
    let mut empty: Vec<i32> = Vec::new();
    assert_eq!(drain_evens(&mut empty).count(), 0);

    let mut odds = vec![1, 3, 5];
    assert_eq!(drain_evens(&mut odds).count(), 0);
    assert_eq!(odds, vec![1, 3, 5]);
}

#[test]
fn drain_evens_drop_early_keeps_unvisited() {
    let mut values = vec![1, 2, 3, 4, 5, 6];
    {
        let mut iter = drain_evens(&mut values);
        assert_eq!(iter.next(), Some(2));
    }
    assert!(values.contains(&1));
    assert!(values.contains(&3));
    assert!(values.contains(&4));
    assert!(values.contains(&5));
    assert!(values.contains(&6));
    assert!(!values.contains(&2));
}

#[test]
fn drain_evens_negative() {
    let mut values = vec![-4, -3, -2, -1, 0, 1, 2];
    let evens: Vec<i32> = drain_evens(&mut values).collect();
    assert_eq!(evens, vec![-4, -2, 0, 2]);
    assert_eq!(values, vec![-3, -1, 1]);
}

#[test]
fn three_mut_distinct() {
    let mut values = vec![10, 20, 30, 40];
    {
        let [x, y, z] = three_mut(&mut values, 3, 0, 2).unwrap();
        *x = 4;
        *y = 1;
        *z = 3;
    }
    assert_eq!(values, vec![1, 20, 3, 4]);
}

#[test]
fn three_mut_rejects_bad_indices() {
    let mut values = vec![1, 2, 3];
    assert!(three_mut(&mut values, 0, 0, 1).is_err());
    assert!(three_mut(&mut values, 0, 1, 1).is_err());
    assert!(three_mut(&mut values, 0, 1, 3).is_err());
    assert!(three_mut(&mut values, usize::MAX, 0, 1).is_err());
}

#[test]
fn three_mut_non_copy() {
    let mut values = vec![String::from("a"), String::from("b"), String::from("c")];
    {
        let [x, y, z] = three_mut(&mut values, 2, 0, 1).unwrap();
        x.push('!');
        y.push('?');
        z.push('.');
    }
    assert_eq!(values, vec!["a?", "b.", "c!"]);
}
