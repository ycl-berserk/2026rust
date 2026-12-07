use task::Flags;

#[test]
fn all_five_formats() {
    assert_eq!(format!("{}", Flags(10)), "10");
    assert_eq!(format!("{:b}", Flags(10)), "1010");
    assert_eq!(format!("{:o}", Flags(10)), "12");
    assert_eq!(format!("{:x}", Flags(10)), "a");
    assert_eq!(format!("{:X}", Flags(10)), "A");
}

#[test]
fn width_and_zero_padding() {
    assert_eq!(format!("{:08b}", Flags(10)), "00001010");
    assert_eq!(format!("{:>8}", Flags(10)), "      10");
    assert_eq!(format!("{:04x}", Flags(10)), "000a");
    assert_eq!(format!("{:04X}", Flags(10)), "000A");
}
