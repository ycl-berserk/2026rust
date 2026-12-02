//! `Packet` —— 与 C `struct packet` 内存布局完全一致的 FFI 结构体。
//!
//! C 布局（System V / MSVC 的通用对齐规则）：
//!
//! ```text
//! offset 0 : uint8_t  kind
//! offset 1 : padding  (0)
//! offset 2 : uint16_t length
//! offset 4 : uint8_t  flags
//! offset 5 : padding  (0)
//! size  = 6
//! align = 2
//! ```

use std::mem::{align_of, size_of};

/// 与 C `struct packet` 布局一致的包结构。
///
/// `#[repr(C)]` 保证字段按 C 规则排布：
/// `kind` 在偏移 0，`length`（对齐 2）在偏移 2，`flags` 在偏移 4，
/// 整体大小 6、对齐 2（尾部 1 字节 padding）。
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Packet {
    pub kind: u8,
    pub length: u16,
    pub flags: u8,
}

// ---- 编译期布局断言（不使用 unsafe）----
// 若 size_of 不等于 6 / align_of 不等于 2，数组长度类型不匹配，编译失败。
const _PACKET_SIZE_IS_6: [u8; 6] = [0u8; size_of::<Packet>()];
const _PACKET_ALIGN_IS_2: [u8; 2] = [0u8; align_of::<Packet>()];

impl Packet {
    /// 按 C 布局把三个字段原样存进结构体。
    #[inline]
    pub fn new(kind: u8, length: u16, flags: u8) -> Packet {
        Packet {
            kind,
            length,
            flags,
        }
    }

    /// 按 C 布局逐字节导出，padding 字节固定为 0。
    ///
    /// - byte 0     = `kind`
    /// - byte 1     = `0`（padding）
    /// - byte 2..=3 = `length` 大端序（高字节在前）
    /// - byte 4     = `flags`
    /// - byte 5     = `0`（padding）
    #[inline]
    pub fn to_bytes(&self) -> [u8; 6] {
        let length = self.length.to_be_bytes();
        [
            self.kind,
            0,
            length[0],
            length[1],
            self.flags,
            0,
        ]
    }

    /// 从 C 布局的字节序列还原。
    ///
    /// - 长度不是 6 → `None`
    /// - 两个 padding 字节（byte 1、byte 5）不为 0 → `None`
    /// - 否则按 `to_bytes` 的逆规则还原
    pub fn from_bytes(bytes: &[u8]) -> Option<Packet> {
        if bytes.len() != 6 {
            return None;
        }
        if bytes[1] != 0 || bytes[5] != 0 {
            return None;
        }
        let length = u16::from_be_bytes([bytes[2], bytes[3]]);
        Some(Packet {
            kind: bytes[0],
            length,
            flags: bytes[4],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_matches_c() {
        assert_eq!(size_of::<Packet>(), 6);
        assert_eq!(align_of::<Packet>(), 2);
    }

    #[test]
    fn new_stores_fields() {
        let p = Packet::new(1, 0x1234, 7);
        assert_eq!(p.kind, 1);
        assert_eq!(p.length, 0x1234);
        assert_eq!(p.flags, 7);
    }

    #[test]
    fn to_bytes_uses_c_layout_with_zero_padding() {
        let p = Packet::new(0xAB, 0x1234, 0xCD);
        assert_eq!(p.to_bytes(), [0xAB, 0x00, 0x12, 0x34, 0xCD, 0x00]);
    }

    #[test]
    fn round_trip() {
        let p = Packet::new(0, 0xFFFF, 255);
        assert_eq!(Packet::from_bytes(&p.to_bytes()), Some(p));

        let q = Packet::new(255, 0, 0);
        assert_eq!(Packet::from_bytes(&q.to_bytes()), Some(q));
    }

    #[test]
    fn rejects_bad_input() {
        assert!(Packet::from_bytes(&[0; 5]).is_none());
        assert!(Packet::from_bytes(&[0; 7]).is_none());
        // padding byte 1 非 0
        assert!(Packet::from_bytes(&[0, 1, 0, 0, 0, 0]).is_none());
        // padding byte 5 非 0
        assert!(Packet::from_bytes(&[0, 0, 0, 0, 0, 1]).is_none());
    }
}
