use task::Acc;

#[test]
fn ops_all_four() {
    assert_eq!((Acc(2) + Acc(3)).0, 5);
    assert_eq!((Acc(2) + &Acc(3)).0, 5);
    assert_eq!((&Acc(2) + Acc(3)).0, 5);
    assert_eq!((&Acc(2) + &Acc(3)).0, 5);
    assert_eq!((Acc(2) * Acc(3)).0, 6);
    assert_eq!((Acc(2) * &Acc(3)).0, 6);
    assert_eq!((&Acc(2) * Acc(3)).0, 6);
    assert_eq!((&Acc(2) * &Acc(3)).0, 6);

    let mut v = Acc(2);
    v += Acc(3);
    v += &Acc(4);
    v *= Acc(2);
    v *= &Acc(3);
    assert_eq!(v.0, 54);
}

#[test]
fn sum_product_and_collect() {
    let values = vec![Acc(2), Acc(3), Acc(4)];
    let owned: Acc = values.iter().map(|v| *v).sum();
    assert_eq!(owned.0, 9);
    let borrowed: Acc = values.iter().sum();
    assert_eq!(borrowed.0, 9);

    let owned: Acc = values.iter().map(|v| *v).product();
    assert_eq!(owned.0, 24);
    let borrowed: Acc = values.iter().product();
    assert_eq!(borrowed.0, 24);

    let collected: Acc = vec![1i64, 2, 3].into_iter().collect();
    assert_eq!(collected.0, 6);
    let numbers = vec![1i64, 2, 3];
    let collected: Acc = numbers.iter().collect();
    assert_eq!(collected.0, 6);

    let empty: Acc = Vec::<Acc>::new().into_iter().sum();
    assert_eq!(empty.0, 0);
    let empty: Acc = Vec::<Acc>::new().into_iter().product();
    assert_eq!(empty.0, 1);
}
