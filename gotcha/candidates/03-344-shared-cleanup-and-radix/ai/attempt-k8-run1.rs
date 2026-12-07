use std::fmt;
use std::fs::{File, TryLockError};
use std::io;

fn try_shared(f: &File) -> io::Result<bool> {
    match f.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Ok(false),
    }
}

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if !try_shared(a)? {
        return Ok(false);
    }

    let got_b = match try_shared(b) {
        Ok(got_b) => got_b,
        Err(e) => {
            let _ = a.unlock();
            return Err(e);
        }
    };

    if !got_b {
        let _ = a.unlock();
        return Ok(false);
    }

    let ra = a.unlock();
    let rb = b.unlock();
    ra?;
    rb?;
    Ok(true)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags(pub u8);

impl fmt::Display for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl fmt::Binary for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Binary::fmt(&self.0, f)
    }
}

impl fmt::Octal for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Octal::fmt(&self.0, f)
    }
}

impl fmt::LowerHex for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerHex::fmt(&self.0, f)
    }
}

impl fmt::UpperHex for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::UpperHex::fmt(&self.0, f)
    }
}
