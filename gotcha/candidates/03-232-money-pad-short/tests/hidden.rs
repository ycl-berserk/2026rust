use task::Money;

#[test]
fn grouping() {
    assert_eq!(format!("{}", Money(123456789)), "1,234,567.89");
    assert_eq!(format!("{}", Money(5)), "0.05");
    assert_eq!(format!("{}", Money(0)), "0.00");
    assert_eq!(format!("{}", Money(-123456789)), "-1,234,567.89");
}

#[test]
fn min_value() {
    assert_eq!(
        format!("{}", Money(i64::MIN)),
        "-92,233,720,368,547,758.08"
    );
}

#[test]
fn plus_flag() {
    assert_eq!(format!("{:+}", Money(123)), "+1.23");
    assert_eq!(format!("{:+}", Money(-123)), "-1.23");
}

#[test]
fn zero_pad_after_sign() {
    assert_eq!(format!("{:08}", Money(123)), "00001.23");
    assert_eq!(format!("{:08}", Money(-123)), "-0001.23");
}

#[test]
fn width_align() {
    assert_eq!(format!("{:>10}", Money(123)), "      1.23");
    assert_eq!(format!("{:<10}", Money(123)), "1.23      ");
    assert_eq!(format!("{:^10}", Money(123)), "   1.23   ");
}
