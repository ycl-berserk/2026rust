use task::Vec3;

fn check(value: Vec3, x: i64, y: i64, z: i64) {
    assert_eq!((value.x, value.y, value.z), (x, y, z));
}

#[test]
fn add_all_four() {
    check(Vec3::new(1, 2, 3) + Vec3::new(4, 5, 6), 5, 7, 9);
    check(Vec3::new(1, 2, 3) + &Vec3::new(4, 5, 6), 5, 7, 9);
    check(&Vec3::new(1, 2, 3) + Vec3::new(4, 5, 6), 5, 7, 9);
    check(&Vec3::new(1, 2, 3) + &Vec3::new(4, 5, 6), 5, 7, 9);
}

#[test]
fn sub_all_four() {
    check(Vec3::new(5, 7, 9) - Vec3::new(1, 2, 3), 4, 5, 6);
    check(Vec3::new(5, 7, 9) - &Vec3::new(1, 2, 3), 4, 5, 6);
    check(&Vec3::new(5, 7, 9) - Vec3::new(1, 2, 3), 4, 5, 6);
    check(&Vec3::new(5, 7, 9) - &Vec3::new(1, 2, 3), 4, 5, 6);
}

#[test]
fn mul_both_forms() {
    check(Vec3::new(1, -2, 3) * 2, 2, -4, 6);
    check(&Vec3::new(1, -2, 3) * 2, 2, -4, 6);
    check(2 * Vec3::new(1, -2, 3), 2, -4, 6);
    check(2 * &Vec3::new(1, -2, 3), 2, -4, 6);
}

#[test]
fn neg_and_sum() {
    check(-Vec3::new(1, -2, 3), -1, 2, -3);
    check(-&Vec3::new(1, -2, 3), -1, 2, -3);

    let values = vec![Vec3::new(1, 2, 3), Vec3::new(4, 5, 6)];
    let owned: Vec3 = values.iter().map(|v| *v).sum();
    check(owned, 5, 7, 9);
    let borrowed: Vec3 = values.iter().sum();
    check(borrowed, 5, 7, 9);

    let empty: Vec3 = Vec::<Vec3>::new().into_iter().sum();
    check(empty, 0, 0, 0);
    let empty: Vec3 = Vec::<Vec3>::new().iter().sum();
    check(empty, 0, 0, 0);
}

#[test]
fn assigns_and_index() {
    let mut v = Vec3::new(1, 2, 3);
    v += Vec3::new(4, 5, 6);
    v += &Vec3::new(1, 1, 1);
    v -= Vec3::new(2, 2, 2);
    v -= &Vec3::new(1, 1, 1);
    v *= 3;
    check(v, 9, 15, 21);

    assert_eq!(v[0], 9);
    assert_eq!(v[1], 15);
    assert_eq!(v[2], 21);
    v[0] = 100;
    v[1] += 1;
    check(v, 100, 16, 21);
}

#[test]
fn chained() {
    let a = Vec3::new(1, 2, 3);
    let b = Vec3::new(4, 5, 6);
    check((&a + &b) * 2 - Vec3::new(1, 1, 1), 9, 13, 17);
    check(-(&a - &b), 3, 3, 3);
}
