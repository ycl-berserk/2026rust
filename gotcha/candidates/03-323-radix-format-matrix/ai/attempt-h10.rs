use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flags(pub u8);

fn radix<'a>(mut value: u8, base: u8, upper: bool, buf: &'a mut [u8; 8]) -> &'a str {
    let mut i = 8usize;
    loop {
        let digit = value % base;
        buf[i - 1] = match digit {
            0..=9 => b'0' + digit,
            _ => {
                let start = if upper { b'A' } else { b'a' };
                start + digit - 10
            }
        };
        i -= 1;
        value /= base;
        if value == 0 {
            break;
        }
    }
    std::str::from_utf8(&buf[i..]).unwrap()
}

impl fmt::Display for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut buf = [0u8; 8];
        let digits = radix(self.0, 10, false, &mut buf);
        f.pad_integral(true, "", digits)
    }
}

impl fmt::Binary for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut buf = [0u8; 8];
        let digits = radix(self.0, 2, false, &mut buf);
        f.pad_integral(true, "0b", digits)
    }
}

impl fmt::Octal for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut buf = [0u8; 8];
        let digits = radix(self.0, 8, false, &mut buf);
        f.pad_integral(true, "0o", digits)
    }
}

impl fmt::LowerHex for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut buf = [0u8; 8];
        let digits = radix(self.0, 16, false, &mut buf);
        f.pad_integral(true, "0x", digits)
    }
}

impl fmt::UpperHex for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut buf = [0u8; 8];
        let digits = radix(self.0, 16, true, &mut buf);
        f.pad_integral(true, "0x", digits)
    }
}
