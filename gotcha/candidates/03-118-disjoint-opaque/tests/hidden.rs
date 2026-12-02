use task::three_mut;

#[test]
fn return_type_is_the_std_error() {
    let mut values = vec![1, 2, 3, 4];
    let result: Result<[&mut i32; 3], std::slice::GetDisjointMutError> =
        three_mut(&mut values, 0, 1, 2);
    assert!(result.is_ok());
}

#[test]
fn mutates_three_positions_in_order() {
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
fn rejects_duplicates() {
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
fn non_copy_types() {
    let mut values = vec![String::from("a"), String::from("b"), String::from("c")];
    {
        let [x, y, z] = three_mut(&mut values, 2, 0, 1).unwrap();
        x.push('!');
        y.push('?');
        z.push('.');
    }
    assert_eq!(values, vec!["a?", "b.", "c!"]);
}
