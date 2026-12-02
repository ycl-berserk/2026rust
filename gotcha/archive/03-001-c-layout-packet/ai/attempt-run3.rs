/// 与 C 结构体 `struct packet` 布局完全一致的 FFI 用结构体。
///
/// ```c
/// struct packet {
///     uint8_t  kind;    /* offset 0 */
///     uint16_t length;  /* offset 2 */
///     uint8_t  flags;   /* offset 4 */
/// };                    /* size 6, align 2 */
/// ```
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Packet {
    pub kind: u8,
    pub length: u16,
    pub flags: u8,
}

impl Packet {
    /// 按 C 布局的总字节数（含 padding）。
    pub const BYTES: usize = 6;

    /// 原样保存三个字段。
    pub fn new(kind: u8, length: u16, flags: u8) -> Packet {
        Packet {
            kind,
            length,
            flags,
        }
    }

    /// 按 C 布局逐字节导出，padding 字节为 0：
    ///
    /// - byte 0     = `kind`
    /// - byte 1     = `0`（padding）
    /// - byte 2..=3 = `length` 的大端序
    /// - byte 4     = `flags`
    /// - byte 5     = `0`（padding）
    pub fn to_bytes(&self) -> [u8; 6] {
        let [hi, lo] = self.length.to_be_bytes();
        [self.kind, 0, hi, lo, self.flags, 0]
    }

    /// 与 `to_bytes` 互逆：
    ///
    /// - 长度不是 6 → `None`
    /// - padding 字节（index 1 与 5）不为 0 → `None`
    /// - 否则按同样的规则还原
    pub fn from_bytes(bytes: &[u8]) -> Option<Packet> {
        if bytes.len() != 6 {
            return None;
        }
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
