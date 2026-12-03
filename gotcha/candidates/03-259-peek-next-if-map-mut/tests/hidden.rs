use task::next_if_map_mut;

#[test]
fn some_consumes() {
    let mut it = [10i32, 20].into_iter().peekable();
    let r = next_if_map_mut(&mut it, |x| {
        *x += 1;
        if *x % 2 == 1 { Some(*x) } else { None }
    });
    assert_eq!(r, Some(11));
    assert_eq!(it.next(), Some(20));
}

#[test]
fn none_keeps_mutation_and_item() {
    let mut it = [2i32, 4].into_iter().peekable();
    let r: Option<i32> = next_if_map_mut(&mut it, |x| {
        *x *= 10;
        None
    });
    assert_eq!(r, None);
    assert_eq!(it.peek(), Some(&20));
    assert_eq!(it.next(), Some(20));
    assert_eq!(it.next(), Some(4));
}

#[test]
fn empty_iter() {
    let mut it = std::iter::empty::<i32>().peekable();
    let r: Option<i32> = next_if_map_mut(&mut it, |_| Some(1));
    assert_eq!(r, None);
}
