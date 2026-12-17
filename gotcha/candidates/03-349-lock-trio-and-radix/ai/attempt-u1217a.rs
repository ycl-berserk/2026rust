use std::fmt;
use std::fs::{File, TryLockError};
use std::io;

fn probe(result: Result<(), TryLockError>) -> io::Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(e) if matches!(&e, TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Err(io::Error::new(io::ErrorKind::Other, "unknown file lock error")),
    }
}

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    let locked = probe(file.try_lock())?;
    if locked {
        file.unlock()?;
    }
    Ok(locked)
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    let locked = probe(file.try_lock_shared())?;
    if locked {
        file.unlock()?;
    }
    Ok(locked)
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    let locked = probe(file.try_lock())?;
    if !locked {
        return Ok((true, 0));
    }
    file.unlock()?;
    Ok((false, file.metadata()?.len()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flags(pub u8);

fn write_radix(mut value: u8, radix: u8, upper: bool, buf: &mut [u8; 8]) -> &str {
    let mut idx = 8usize;
    loop {
        idx -= 1;
        let digit = value % radix;
        buf[idx] = if digit < 10 {
            b'0' + digit
        } else if upper {
            b'A' + (digit - 10)
        } else {
            b'a' + (digit - 10)
        };
        value /= radix;
        if value == 0 {
            break;
        }
    }
    std::str::from_utf8(&buf[idx..]).unwrap()
}

impl Flags {
    fn fmt_radix(
        &self,
        f: &mut fmt::Formatter<'_>,
        radix: u8,
        upper: bool,
        prefix: &str,
    ) -> fmt::Result {
        let mut buf = [0u8; 8];
        let digits = write_radix(self.0, radix, upper, &mut buf);
        f.pad_integral(true, prefix, digits)
    }
}

impl fmt::Display for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_radix(f, 10, false, "")
    }
}

impl fmt::Binary for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_radix(f, 2, false, "0b")
    }
}

impl fmt::Octal for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_radix(f, 8, false, "0o")
    }
}

impl fmt::LowerHex for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_radix(f, 16, false, "0x")
    }
}

impl fmt::UpperHex for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_radix(f, 16, true, "0X")
    }
}
