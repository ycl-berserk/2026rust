use task::subslice_range;

#[test]
fn actual_subslices() {
    let v = [10i32, 20, 30, 40, 50];
    assert_eq!(subslice_range(&v, &v[1..4]), Some(1..4));
    assert_eq!(subslice_range(&v, &v[..]), Some(0..5));
    assert_eq!(subslice_range(&v, &v[4..]), Some(4..5));
}

#[test]
fn equal_but_separate_is_none() {
    let v = [1i32, 2, 3];
    let copy = vec![2i32, 3];
    assert_eq!(subslice_range(&v, &copy), None);

    let same = [2i32, 3];
    assert_eq!(subslice_range(&v, &same), None);

    let strings = vec![String::from("b"), String::from("c")];
    let other = vec![String::from("b"), String::from("c")];
    assert_eq!(subslice_range(&strings, &other), None);
}

#[test]
fn from_other_allocation_is_none() {
    let v = [1i32, 2, 3];
    let w = [3i32, 4];
    assert_eq!(subslice_range(&v, &w), None);
}

#[test]
#[should_panic]
fn zst_panics() {
    let v = [(), ()];
    let sub = [()];
    let _ = subslice_range(&v, &sub);
}
