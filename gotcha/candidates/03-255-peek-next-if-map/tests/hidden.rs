use task::next_if_map;

#[test]
fn ok_consumes() {
    let mut it = [1i32, 2, 3].into_iter().peekable();
    let r = next_if_map(&mut it, |x| if x % 2 == 1 { Ok(x * 10) } else { Err(x) });
    assert_eq!(r, Some(10));
    assert_eq!(it.next(), Some(2));
}

#[test]
fn err_keeps_item_at_front() {
    let mut it = [1i32, 2, 3].into_iter().peekable();
    let r: Option<i32> = next_if_map(&mut it, |x| if x == 2 { Ok(x) } else { Err(x) });
    assert_eq!(r, None);
    assert_eq!(it.peek(), Some(&1));
    assert_eq!(it.next(), Some(1));
    assert_eq!(it.next(), Some(2));
    assert_eq!(it.next(), Some(3));
}

#[test]
fn empty_iter() {
    let mut it = std::iter::empty::<i32>().peekable();
    let r: Option<i32> = next_if_map(&mut it, |x| Ok(x));
    assert_eq!(r, None);
}
