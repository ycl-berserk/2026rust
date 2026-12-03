use task::element_offset;

#[test]
fn finds_actual_element() {
    let v = vec![String::from("a"), String::from("b"), String::from("c")];
    assert_eq!(element_offset(&v, &v[1]), Some(1));
    assert_eq!(element_offset(&v, &v[2]), Some(2));
}

#[test]
fn rejects_equal_but_separate() {
    let v = vec![10i32, 20, 30];
    let same = 20;
    assert_eq!(element_offset(&v, &same), None);

    let s = vec![String::from("x"), String::from("y")];
    let other = String::from("y");
    assert_eq!(element_offset(&s, &other), None);
}

#[test]
fn duplicate_values_use_identity() {
    let v = vec![5i32, 5, 5];
    let other = 5;
    assert_eq!(element_offset(&v, &other), None);
    assert_eq!(element_offset(&v, &v[2]), Some(2));
}

#[test]
fn outside_subslice_is_none() {
    let v = [1i32, 2, 3, 4];
    let s = &v[1..3];
    assert_eq!(element_offset(s, &v[1]), Some(0));
    assert_eq!(element_offset(s, &v[0]), None);
    assert_eq!(element_offset(s, &v[3]), None);
}

#[test]
#[should_panic]
fn zst_panics() {
    let v = [(), ()];
    let e = ();
    let _ = element_offset(&v, &e);
}
