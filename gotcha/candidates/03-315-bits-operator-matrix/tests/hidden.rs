use task::Bits;

#[test]
fn bit_and_all_four() {
    assert_eq!((Bits(0b1100) & Bits(0b1010)).0, 0b1000);
    assert_eq!((Bits(0b1100) & &Bits(0b1010)).0, 0b1000);
    assert_eq!((&Bits(0b1100) & Bits(0b1010)).0, 0b1000);
    assert_eq!((&Bits(0b1100) & &Bits(0b1010)).0, 0b1000);
}

#[test]
fn bit_or_xor_all_four() {
    assert_eq!((Bits(0b1100) | Bits(0b1010)).0, 0b1110);
    assert_eq!((Bits(0b1100) | &Bits(0b1010)).0, 0b1110);
    assert_eq!((&Bits(0b1100) | Bits(0b1010)).0, 0b1110);
    assert_eq!((&Bits(0b1100) | &Bits(0b1010)).0, 0b1110);

    assert_eq!((Bits(0b1100) ^ Bits(0b1010)).0, 0b0110);
    assert_eq!((Bits(0b1100) ^ &Bits(0b1010)).0, 0b0110);
    assert_eq!((&Bits(0b1100) ^ Bits(0b1010)).0, 0b0110);
    assert_eq!((&Bits(0b1100) ^ &Bits(0b1010)).0, 0b0110);
}

#[test]
fn not_and_shifts() {
    assert_eq!((!Bits(0)).0, u64::MAX);
    assert_eq!((!&Bits(0)).0, u64::MAX);
    assert_eq!((Bits(1) << 3).0, 8);
    assert_eq!((&Bits(1) << 3).0, 8);
    assert_eq!((Bits(16) >> 2).0, 4);
    assert_eq!((&Bits(16) >> 2).0, 4);
}

#[test]
fn assigns() {
    let mut b = Bits(0b1100);
    b &= Bits(0b1010);
    assert_eq!(b.0, 0b1000);
    b |= &Bits(0b0011);
    assert_eq!(b.0, 0b1011);
    b ^= Bits(0b1111);
    assert_eq!(b.0, 0b0100);
}
