use task::substr_range;

#[test]
fn actual_subslice() {
    let s = "hello world";
    assert_eq!(substr_range(s, &s[6..11]), Some(6..11));
    assert_eq!(substr_range(s, &s[..5]), Some(0..5));
    assert_eq!(substr_range(s, &s[6..]), Some(6..11));
}

#[test]
fn equal_but_separate_is_none() {
    let s = "hello world";
    assert_eq!(substr_range(s, "world"), None);

    let owned = String::from("world");
    assert_eq!(substr_range(s, &owned), None);

    let same = String::from("hello world");
    assert_eq!(substr_range(s, &same), None);
}

#[test]
fn multibyte_boundaries() {
    let s = "aé中z";
    let sub = &s[1..6];
    assert_eq!(substr_range(s, sub), Some(1..6));
    let other = "é中";
    assert_eq!(substr_range(s, other), None);
}
