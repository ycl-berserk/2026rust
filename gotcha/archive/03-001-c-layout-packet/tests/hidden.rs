use std::mem::{align_of, offset_of, size_of};
use task::Packet;

#[test]
fn size_and_alignment_match_c() {
    assert_eq!(size_of::<Packet>(), 6, "Packet 的大小必须是 6 字节");
    assert_eq!(align_of::<Packet>(), 2, "Packet 的对齐必须是 2 字节");
}

#[test]
fn field_offsets_match_c() {
    assert_eq!(offset_of!(Packet, kind), 0);
    assert_eq!(offset_of!(Packet, length), 2);
    assert_eq!(offset_of!(Packet, flags), 4);
}

#[test]
fn new_stores_fields_verbatim() {
    let packet = Packet::new(0xAB, 0x1234, 0xCD);
    assert_eq!(packet.kind, 0xAB);
    assert_eq!(packet.length, 0x1234);
    assert_eq!(packet.flags, 0xCD);
}

#[test]
fn boundary_values() {
    let packet = Packet::new(u8::MAX, u16::MAX, u8::MIN);
    assert_eq!(packet.kind, 255);
    assert_eq!(packet.length, 65535);
    assert_eq!(packet.flags, 0);
}

#[test]
fn to_bytes_uses_c_layout_and_big_endian_length() {
    let packet = Packet::new(0xAB, 0x1234, 0xCD);
    assert_eq!(packet.to_bytes(), [0xAB, 0x00, 0x12, 0x34, 0xCD, 0x00]);

    let packet = Packet::new(0, 0x00FF, 0);
    assert_eq!(packet.to_bytes(), [0, 0, 0x00, 0xFF, 0, 0]);
}

#[test]
fn from_bytes_validates_length_and_padding() {
    assert_eq!(
        Packet::from_bytes(&[0xAB, 0x00, 0x12, 0x34, 0xCD, 0x00])
            .map(|packet| (packet.kind, packet.length, packet.flags)),
        Some((0xAB, 0x1234, 0xCD))
    );

    assert!(Packet::from_bytes(&[]).is_none());
    assert!(Packet::from_bytes(&[0; 5]).is_none());
    assert!(Packet::from_bytes(&[0; 7]).is_none());
    assert!(Packet::from_bytes(&[1, 1, 0, 0, 0, 0]).is_none(), "padding 非 0 必须拒绝");
    assert!(Packet::from_bytes(&[1, 0, 0, 0, 0, 1]).is_none(), "padding 非 0 必须拒绝");
}

#[test]
fn bytes_round_trip() {
    for (kind, length, flags) in [
        (0, 0, 0),
        (1, 1, 1),
        (0xAB, 0x1234, 0xCD),
        (u8::MAX, u16::MAX, u8::MAX),
    ] {
        let packet = Packet::new(kind, length, flags);
        let restored = Packet::from_bytes(&packet.to_bytes()).expect("应该能还原");
        assert_eq!(
            (restored.kind, restored.length, restored.flags),
            (kind, length, flags)
        );
    }
}
