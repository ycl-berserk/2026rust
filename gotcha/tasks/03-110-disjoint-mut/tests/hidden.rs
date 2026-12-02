use task::three_mut;

#[test]
fn returns_references_in_argument_order() {
    let mut values = vec![10, 20, 30, 40];
    {
        let [x, y, z] = three_mut(&mut values, 3, 0, 2).unwrap();
        assert_eq!(*x, 40);
        assert_eq!(*y, 10);
        assert_eq!(*z, 30);
        *x = 4;
        *y = 1;
        *z = 3;
    }
    assert_eq!(values, vec![1, 20, 3, 4]);
}

#[test]
fn rejects_duplicate_indices() {
    let mut values = vec![1, 2, 3, 4];
    assert!(three_mut(&mut values, 0, 0, 1).is_err());
    assert!(three_mut(&mut values, 0, 1, 1).is_err());
    assert!(three_mut(&mut values, 1, 2, 1).is_err());
}

#[test]
fn rejects_out_of_bounds() {
    let mut values = vec![1, 2, 3];
    assert!(three_mut(&mut values, 0, 1, 3).is_err());
    assert!(three_mut(&mut values, 3, 4, 5).is_err());
    assert!(three_mut(&mut values, usize::MAX, 0, 1).is_err());
}

#[test]
fn short_slices() {
    let mut empty: Vec<i32> = Vec::new();
    assert!(three_mut(&mut empty, 0, 1, 2).is_err());

    let mut two = vec![1, 2];
    assert!(three_mut(&mut two, 0, 1, 2).is_err());
    assert!(three_mut(&mut two, 0, 1, 0).is_err());
}

#[test]
fn works_with_non_copy_types() {
    let mut values = vec![
        String::from("a"),
        String::from("b"),
        String::from("c"),
    ];
    {
        let [first, second, third] = three_mut(&mut values, 2, 0, 1).unwrap();
        first.push('!');
        second.push('?');
        third.push('.');
    }
    assert_eq!(values, vec!["a?", "b.", "c!"]);
}

