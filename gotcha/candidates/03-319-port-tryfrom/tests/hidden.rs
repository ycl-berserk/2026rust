use task::Port;

#[test]
fn string_ports() {
    assert_eq!(Port::try_from("80"), Ok(Port(80)));
    assert_eq!(Port::try_from("1"), Ok(Port(1)));
    assert_eq!(Port::try_from("65535"), Ok(Port(65535)));
    assert!(Port::try_from("0").is_err());
    assert!(Port::try_from("65536").is_err());
    assert!(Port::try_from("abc").is_err());
    assert!(Port::try_from("").is_err());
    assert!(Port::try_from("-1").is_err());
}

#[test]
fn numeric_ports() {
    assert_eq!(Port::try_from(443u32), Ok(Port(443)));
    assert_eq!(Port::try_from(65535u32), Ok(Port(65535)));
    assert!(Port::try_from(0u32).is_err());
    assert!(Port::try_from(65536u32).is_err());
    assert!(Port::try_from(u32::MAX).is_err());
}
