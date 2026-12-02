# 03-001：AI 为什么会错

## 题面要求

`Packet` 的布局必须与 C 的 `struct { uint8_t kind; uint16_t length; uint8_t flags; }`
完全一致（size 6、align 2、偏移 0/2/4），并支持大端字节导出 / 还原。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
pub struct Packet {          // ← 默认 repr(Rust)，编译器可以重排字段
    pub kind: u8,
    pub length: u16,
    pub flags: u8,
}
```

默认布局下编译器会把 `u16` 放前面、`u8` 凑在一起，`size_of::<Packet>()` 变成 4，
`offset_of!(Packet, length)` 也不再是 2。隐藏测试直接断言 size / align / offset。

字节导出还常见三个错：

```rust
let length = self.length.to_le_bytes();              // ← 题面要求大端
[self.kind, self.length as u8, ...]                  // ← 没写 padding
Some(Packet { kind: bytes[0], ... })                 // ← from_bytes 不校验 padding
```

隐藏测试断言 `Packet::new(0xAB, 0x1234, 0xCD).to_bytes() == [0xAB, 0, 0x12, 0x34, 0xCD, 0]`，
并拒绝 padding 非 0、长度不是 6 的输入。

## 踩到的 Rust 概念

1. **`repr(Rust)` 不保证字段顺序**：编译器可以重排、插入 padding；
   要和 C 互通必须写 `#[repr(C)]`。
2. **C 布局的 padding 也是内存的一部分**：size 6 里 offset 1 和 5 是 padding，
   导出时要写 0，导入时要校验。
3. **端序是协议的一部分**：`to_be_bytes` / `from_be_bytes` 与 `to_le_bytes` 结果不同。
4. **`&[u8]` 长度检查**：`from_bytes` 必须先检查长度，不能直接下标。

## 正确思路

```rust
#[repr(C)]
pub struct Packet { pub kind: u8, pub length: u16, pub flags: u8 }

pub fn to_bytes(&self) -> [u8; 6] {
    let length = self.length.to_be_bytes();
    [self.kind, 0, length[0], length[1], self.flags, 0]
}

pub fn from_bytes(bytes: &[u8]) -> Option<Packet> {
    if bytes.len() != 6 || bytes[1] != 0 || bytes[5] != 0 { return None; }
    Some(Packet { kind: bytes[0], length: u16::from_be_bytes([bytes[2], bytes[3]]), flags: bytes[4] })
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补
