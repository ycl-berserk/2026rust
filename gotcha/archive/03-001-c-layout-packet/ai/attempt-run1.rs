//! 与 C 结构体 `struct packet` 完全一致的 FFI 布局实现。
//!
//! ```text
//! struct packet {
//!     uint8_t  kind;    /* offset 0 */
//!     uint16_t length;  /* offset 2 */
//!     uint8_t  flags;   /* offset 4 */
//! };                    /* size 6, align 2, padding at 1 and 5 */
//! ```

/// 与上面的 C 结构体二进制兼容。
///
/// `#[repr(C)]` 强制使用 C 的布局规则：
/// `kind` 偏移 0、`length` 偏移 2、`flags` 偏移 4，
/// 偏移 1 与 5 是 padding，`size_of == 6`、`align_of == 2`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Packet {
    pub kind: u8,
    pub length: u16,
    pub flags: u8,
}

// 编译期断言：大小必须为 6，对齐必须为 2（不含 unsafe）。
const _: [(); 6] = [(); std::mem::size_of::<Packet>()];
const _: [(); 2] = [(); std::mem::align_of::<Packet>()];

impl Packet {
    /// 原样保存三个字段。
    pub fn new(kind: u8, length: u16, flags: u8) -> Packet {
        Packet {
            kind,
            length,
            flags,
        }
    }

    /// 按 C 布局逐字节导出，padding 字节固定为 0。
    ///
    /// - byte 0      = `kind`
    /// - byte 1      = 0（padding）
    /// - byte 2..=3  = `length` 的大端序（高字节在前）
    /// - byte 4      = `flags`
    /// - byte 5      = 0（padding）
    pub fn to_bytes(&self) -> [u8; 6] {
        let be = self.length.to_be_bytes();
        [
            self.kind, // 偏移 0
            0,         // 偏移 1：padding
            be[0],     // 偏移 2：length 高字节
            be[1],     // 偏移 3：length 低字节
            self.flags, // 偏移 4
            0,         // 偏移 5：padding
        ]
    }

    /// 与 `to_bytes` 互逆的还原：
    /// 长度必须为 6，两个 padding 字节必须为 0，否则返回 `None`。
    pub fn from_bytes(bytes: &[u8]) -> Option<Packet> {
        if bytes.len() != 6 {
            return None;
        }
        // 偏移 1、5 是 padding，必须为 0。
        if bytes[1] != 0 || bytes[5] != 0 {
            return None;
        }
        Some(Packet {
            kind: bytes[0],
            length: u16::from_be_bytes([bytes[2], bytes[3]]),
            flags: bytes[4],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Packet;

    #[test]
    fn layout_matches_c() {
        assert_eq!(std::mem::size_of::<Packet>(), 6);
        assert_eq!(std::mem::align_of::<Packet>(), 2);

        let p = Packet::new(0, 0, 0);
        let base = &p as *const Packet as *const u8;

        assert!(std::ptr::eq(
            base.wrapping_add(0),
            std::ptr::addr_of!(p.kind) as *const u8
        ));
        assert!(std::ptr::eq(
            base.wrapping_add(2),
            std::ptr::addr_of!(p.length) as *const u8
        ));
        assert!(std::ptr::eq(
            base.wrapping_add(4),
            std::ptr::addr_of!(p.flags) as *const u8
        ));
    }

    #[test]
    fn new_stores_fields() {
        let p = Packet::new(0x12, 0x3456, 0x78);
        assert_eq!(p.kind, 0x12);
        assert_eq!(p.length, 0x3456);
        assert_eq!(p.flags, 0x78);
    }

    #[test]
    fn to_bytes_uses_big_endian_and_zero_padding() {
        assert_eq!(
            Packet::new(0x12, 0x3456, 0x78).to_bytes(),
            [0x12, 0x00, 0x34, 0x56, 0x78, 0x00]
        );
        assert_eq!(
            Packet::new(0xFF, 0xFFFF, 0xFF).to_bytes(),
            [0xFF, 0x00, 0xFF, 0xFF, 0xFF, 0x00]
        );
    }

    #[test]
    fn roundtrip() {
        for &(kind, length, flags) in &[
            (0u8, 0u16, 0u8),
            (1, 0x00FF, 2),
            (0xFF, 0xFF00, 0xFF),
            (0xA5, 0x1234, 0x5A),
        ] {
            let p = Packet::new(kind, length, flags);
            assert_eq!(Packet::from_bytes(&p.to_bytes()), Some(p));
        }
    }

    #[test]
    fn from_bytes_rejects_bad_input() {
        assert_eq!(Packet::from_bytes(&[]), None);
        assert_eq!(Packet::from_bytes(&[0, 0, 0, 0, 0]), None);
        assert_eq!(Packet::from_bytes(&[0, 0, 0, 0, 0, 0, 0]), None);
        // padding 必须为 0
        assert_eq!(Packet::from_bytes(&[1, 1, 0, 0, 0, 0]), None);
        assert_eq!(Packet::from_bytes(&[1, 0, 0, 0, 0, 1]), None);
    }
}
