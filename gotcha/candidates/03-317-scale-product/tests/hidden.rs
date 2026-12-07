use task::Scale;

#[test]
fn add_mul_all_four() {
    assert_eq!((Scale(2) + Scale(3)).0, 5);
    assert_eq!((Scale(2) + &Scale(3)).0, 5);
    assert_eq!((&Scale(2) + Scale(3)).0, 5);
    assert_eq!((&Scale(2) + &Scale(3)).0, 5);

    assert_eq!((Scale(2) * Scale(3)).0, 6);
    assert_eq!((Scale(2) * &Scale(3)).0, 6);
    assert_eq!((&Scale(2) * Scale(3)).0, 6);
    assert_eq!((&Scale(2) * &Scale(3)).0, 6);
}

#[test]
fn assigns() {
    let mut v = Scale(2);
    v += Scale(3);
    v += &Scale(4);
    v *= Scale(2);
    v *= &Scale(3);
    assert_eq!(v.0, 54);
}

#[test]
fn sum_and_product_owned_borrowed() {
    let values = vec![Scale(2), Scale(3), Scale(4)];

    let owned: Scale = values.iter().map(|v| *v).sum();
    assert_eq!(owned.0, 9);
    let borrowed: Scale = values.iter().sum();
    assert_eq!(borrowed.0, 9);

    let owned: Scale = values.iter().map(|v| *v).product();
    assert_eq!(owned.0, 24);
    let borrowed: Scale = values.iter().product();
    assert_eq!(borrowed.0, 24);

    let empty: Scale = Vec::<Scale>::new().into_iter().sum();
    assert_eq!(empty.0, 0);
    let empty: Scale = Vec::<Scale>::new().iter().sum();
    assert_eq!(empty.0, 0);

    let empty: Scale = Vec::<Scale>::new().into_iter().product();
    assert_eq!(empty.0, 1);
    let empty: Scale = Vec::<Scale>::new().iter().product();
    assert_eq!(empty.0, 1);
}
