use task::Countdown;

#[test]
fn forward_and_reverse() {
    assert_eq!(Countdown::new(3).collect::<Vec<_>>(), vec![3, 2, 1, 0]);
    assert_eq!(Countdown::new(3).rev().collect::<Vec<_>>(), vec![0, 1, 2, 3]);
    assert_eq!(Countdown::new(0).collect::<Vec<_>>(), vec![0]);
}

#[test]
fn exact_size_and_mixed_ends() {
    let mut it = Countdown::new(3);
    assert_eq!(it.len(), 4);
    assert_eq!(it.next(), Some(3));
    assert_eq!(it.len(), 3);
    assert_eq!(it.next_back(), Some(0));
    assert_eq!(it.len(), 2);
    assert_eq!(it.next(), Some(2));
    assert_eq!(it.next_back(), Some(1));
    assert_eq!(it.len(), 0);
    assert_eq!(it.next(), None);
    assert_eq!(it.next_back(), None);
    assert_eq!(it.next(), None);
}

#[test]
fn size_hint_and_rev_len() {
    let it = Countdown::new(4);
    assert_eq!(it.size_hint(), (5, Some(5)));
    assert_eq!(Countdown::new(4).rev().len(), 5);
}
