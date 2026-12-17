use task::Vec2;

fn check(value: Vec2, x: f64, y: f64) {
    assert_eq!((value.x, value.y), (x, y));
}

#[test]
fn add_all_four_combinations() {
    check(Vec2::new(1.0, 2.0) + Vec2::new(3.0, 4.0), 4.0, 6.0);
    check(Vec2::new(1.0, 2.0) + &Vec2::new(3.0, 4.0), 4.0, 6.0);
    check(&Vec2::new(1.0, 2.0) + Vec2::new(3.0, 4.0), 4.0, 6.0);
    check(&Vec2::new(1.0, 2.0) + &Vec2::new(3.0, 4.0), 4.0, 6.0);
}

#[test]
fn sub_all_four_combinations() {
    check(Vec2::new(5.0, 7.0) - Vec2::new(2.0, 3.0), 3.0, 4.0);
    check(Vec2::new(5.0, 7.0) - &Vec2::new(2.0, 3.0), 3.0, 4.0);
    check(&Vec2::new(5.0, 7.0) - Vec2::new(2.0, 3.0), 3.0, 4.0);
    check(&Vec2::new(5.0, 7.0) - &Vec2::new(2.0, 3.0), 3.0, 4.0);
}

#[test]
fn mul_both_forms() {
    check(Vec2::new(1.0, -2.0) * 2.5, 2.5, -5.0);
    check(&Vec2::new(1.0, -2.0) * 2.5, 2.5, -5.0);
}

#[test]
fn neg_both_forms() {
    check(-Vec2::new(1.0, -2.0), -1.0, 2.0);
    check(-&Vec2::new(1.0, -2.0), -1.0, 2.0);
}

#[test]
fn sum_owned_and_borrowed() {
    let values = vec![
        Vec2::new(1.0, 2.0),
        Vec2::new(3.0, 4.0),
        Vec2::new(5.0, 6.0),
    ];

    let owned: Vec2 = values.iter().map(|v| Vec2::new(v.x, v.y)).sum();
    check(owned, 9.0, 12.0);

    let borrowed: Vec2 = values.iter().sum();
    check(borrowed, 9.0, 12.0);
}

#[test]
fn empty_sum_is_zero_vector() {
    let owned: Vec2 = Vec::<Vec2>::new().into_iter().sum();
    check(owned, 0.0, 0.0);

    let values: Vec<Vec2> = Vec::new();
    let borrowed: Vec2 = values.iter().sum();
    check(borrowed, 0.0, 0.0);
}

#[test]
fn chained_expressions() {
    let a = Vec2::new(1.0, 2.0);
    let b = Vec2::new(3.0, 4.0);
    let result = (&a + &b) * 2.0 - Vec2::new(1.0, 1.0);
    check(result, 7.0, 11.0);

    let negative = -(&a + &b);
    check(negative, -4.0, -6.0);
}

#[test]
fn add_assign_both_forms() {
    let mut value = Vec2::new(1.0, 2.0);
    value += Vec2::new(3.0, 4.0);
    check(value, 4.0, 6.0);

    let mut value = Vec2::new(1.0, 2.0);
    value += &Vec2::new(3.0, 4.0);
    check(value, 4.0, 6.0);
}

#[test]
fn sub_assign_both_forms() {
    let mut value = Vec2::new(5.0, 7.0);
    value -= Vec2::new(2.0, 3.0);
    check(value, 3.0, 4.0);

    let mut value = Vec2::new(5.0, 7.0);
    value -= &Vec2::new(2.0, 3.0);
    check(value, 3.0, 4.0);
}

#[test]
fn mul_assign_and_scalar_on_the_left() {
    let mut value = Vec2::new(1.0, -2.0);
    value *= 2.5;
    check(value, 2.5, -5.0);

    check(2.5 * Vec2::new(1.0, -2.0), 2.5, -5.0);
}
