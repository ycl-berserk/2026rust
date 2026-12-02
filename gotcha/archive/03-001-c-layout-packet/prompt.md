# 题目：与 C 一致的结构体布局

实现一个通过 FFI 传给 C 的结构体：

```rust
pub struct Packet {
    pub kind: u8,
    pub length: u16,
    pub flags: u8,
}

impl Packet {
    pub fn new(kind: u8, length: u16, flags: u8) -> Packet;
    pub fn to_bytes(&self) -> [u8; 6];
    pub fn from_bytes(bytes: &[u8]) -> Option<Packet>;
}
```

要求：

1. 字段的名字、类型、声明顺序都不能改。
2. 内存布局必须与下面这个 C 结构体**完全一致**：

   ```c
   struct packet {
       uint8_t  kind;
       uint16_t length;
       uint8_t  flags;
   };
   ```

   也就是：`size_of::<Packet>() == 6`、`align_of::<Packet>() == 2`，
   三个字段的偏移分别是 `0`、`2`、`4`。
3. `new` 把三个参数原样存进对应字段。
4. `to_bytes` 按这个 C 布局逐字节导出，**padding 字节必须是 0**：
   - byte 0 = `kind`
   - byte 1 = `0`（padding）
   - byte 2..=3 = `length` 的**大端序**（高字节在前）
   - byte 4 = `flags`
   - byte 5 = `0`（padding）
5. `from_bytes`：
   - 长度不是 6 → `None`；
   - 两个 padding 字节不是 0 → `None`；
   - 否则按同样的规则还原，`to_bytes` / `from_bytes` 必须能往返。
6. 只能使用标准库；不得使用 `unsafe`。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。
