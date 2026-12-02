//! 与 C 结构体 ABI 一致的 Packet。
//!
//! 默认的 `repr(Rust)` 允许编译器重排字段（这里会变成 size 4、align 2），
//! 要得到 C 的布局必须显式写 `#[repr(C)]`。

#[repr(C)]
pub struct Packet {
    pub kind: u8,
    pub length: u16,
    pub flags: u8,
}

impl Packet {
    pub fn new(kind: u8, length: u16, flags: u8) -> Packet {
        Packet {
            kind,
            length,
            flags,
        }
    }

    pub fn to_bytes(&self) -> [u8; 6] {
        let length = self.length.to_be_bytes();
        [self.kind, 0, length[0], length[1], self.flags, 0]
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Packet> {
        if bytes.len() != 6 || bytes[1] != 0 || bytes[5] != 0 {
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
    use super::*;
    use std::mem::size_of;

    #[test]
    fn has_c_layout() {
        assert_eq!(size_of::<Packet>(), 6);
        let packet = Packet::new(1, 2, 3);
        assert_eq!((packet.kind, packet.length, packet.flags), (1, 2, 3));
    }
}
