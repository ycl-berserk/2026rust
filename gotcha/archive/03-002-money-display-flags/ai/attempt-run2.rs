use std::fmt;

/// A monetary amount stored as a whole number of cents (1 yuan = 100 cents).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money {
    cents: i64,
}

impl Money {
    /// Creates a `Money` from a number of cents.
    pub fn new(cents: i64) -> Money {
        Money { cents }
    }

    /// Returns the amount in cents.
    pub fn cents(&self) -> i64 {
        self.cents
    }
}

/// Appends the decimal representation of `n` to `s` without any overflow risk.
fn push_u64(s: &mut String, mut n: u64) {
    if n == 0 {
        s.push('0');
        return;
    }
    // u64 needs at most 20 decimal digits.
    let mut buf = [0u8; 20];
    let mut len = 0usize;
    while n > 0 {
        buf[len] = b'0' + (n % 10) as u8;
        n /= 10;
        len += 1;
    }
    while len > 0 {
        len -= 1;
        s.push(buf[len] as char);
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Absolute value as u64 so that i64::MIN cannot overflow.
        let abs: u64 = self.cents.unsigned_abs();
        let yuan = abs / 100;
        let frac = abs % 100;

        // Build the "yuan.ff" body first, then let `pad` handle width / fill / align.
        let mut s = String::new();

        if self.cents < 0 {
            s.push('-');
        } else if f.sign_plus() {
            s.push('+');
        }

        push_u64(&mut s, yuan);
        s.push('.');
        s.push((b'0' + (frac / 10) as u8) as char);
        s.push((b'0' + (frac % 10) as u8) as char);

        f.pad(&s)
    }
}
