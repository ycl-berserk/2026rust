use task::Numbers;

#[test]
fn all_index_forms() {
    let mut n = Numbers(vec![10, 20, 30, 40]);
    assert_eq!(n[1], 20);
    assert_eq!(&n[1..3], &[20, 30]);
    assert_eq!(&n[2..], &[30, 40]);
    assert_eq!(&n[..2], &[10, 20]);
    assert_eq!(&n[..], &[10, 20, 30, 40]);
    assert_eq!(&n[1..=2], &[20, 30]);

    n[0] = 1;
    n[1..3][1] = 99;
    n[..2][1] = 88;
    assert_eq!(n.0, vec![1, 88, 99, 40]);
}
