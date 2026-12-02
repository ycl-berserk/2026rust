use task::Money;

#[test]
fn basic_amounts() {
    assert_eq!(format!("{}", Money::new(123)), "1.23");
    assert_eq!(format!("{}", Money::new(5)), "0.05");
    assert_eq!(format!("{}", Money::new(100)), "1.00");
    assert_eq!(format!("{}", Money::new(0)), "0.00");
    assert_eq!(format!("{}", Money::new(9)), "0.09");
    assert_eq!(format!("{}", Money::new(999)), "9.99");
}

#[test]
fn negative_amounts() {
    assert_eq!(format!("{}", Money::new(-5)), "-0.05");
    assert_eq!(format!("{}", Money::new(-123)), "-1.23");
    assert_eq!(format!("{}", Money::new(-100)), "-1.00");
}

#[test]
fn minimum_i64_does_not_overflow() {
    assert_eq!(
        format!("{}", Money::new(i64::MIN)),
        "-92,233,720,368,547,758.08"
    );
}

#[test]
fn width_and_alignment() {
    assert_eq!(format!("{:>8}", Money::new(123)), "    1.23");
    assert_eq!(format!("{:<8}", Money::new(123)), "1.23    ");
    assert_eq!(format!("{:^8}", Money::new(123)), "  1.23  ");
    assert_eq!(format!("{:^9}", Money::new(123)), "  1.23   ");
    assert_eq!(format!("{:>10}", Money::new(-123)), "     -1.23");
}

#[test]
fn fill_character() {
    assert_eq!(format!("{:*>8}", Money::new(123)), "****1.23");
    assert_eq!(format!("{:*<8}", Money::new(123)), "1.23****");
    assert_eq!(format!("{:*^8}", Money::new(123)), "**1.23**");
}

#[test]
fn sign_plus() {
    assert_eq!(format!("{:+}", Money::new(123)), "+1.23");
    assert_eq!(format!("{:+}", Money::new(0)), "+0.00");
    assert_eq!(format!("{:+}", Money::new(-123)), "-1.23");
}

#[test]
fn sign_plus_with_width() {
    assert_eq!(format!("{:+>8}", Money::new(123)), "++++1.23");
    assert_eq!(format!("{:>8}", Money::new(123)), "    1.23");
}

#[test]
fn cents_accessor() {
    assert_eq!(Money::new(42).cents(), 42);
    assert_eq!(Money::new(i64::MIN).cents(), i64::MIN);
}

#[test]
fn groups_thousands_with_commas() {
    assert_eq!(format!("{}", Money::new(100000)), "1,000.00");
    assert_eq!(format!("{}", Money::new(123456789)), "1,234,567.89");
    assert_eq!(format!("{}", Money::new(-123456789)), "-1,234,567.89");
    assert_eq!(format!("{}", Money::new(999999999)), "9,999,999.99");
}

#[test]
fn zero_fill_is_sign_aware() {
    assert_eq!(format!("{:08}", Money::new(123)), "00001.23");
    assert_eq!(format!("{:08}", Money::new(-123)), "-0001.23");
    assert_eq!(format!("{:09}", Money::new(1234)), "000012.34");
    assert_eq!(format!("{:08}", Money::new(0)), "00000.00");
}

#[test]
fn zero_fill_with_grouping() {
    assert_eq!(format!("{:015}", Money::new(123456789)), "0001,234,567.89");
    assert_eq!(format!("{:016}", Money::new(-123456789)), "-0001,234,567.89");
}
