use std::ops::{
    BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not, Shl, Shr,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Bits(pub u64);

impl Bits {
    pub fn new(value: u64) -> Bits {
        Bits(value)
    }
}

// ---- BitAnd ----

impl BitAnd<Bits> for Bits {
    type Output = Bits;
    fn bitand(self, rhs: Bits) -> Bits {
        Bits(self.0 & rhs.0)
    }
}

impl<'a> BitAnd<&'a Bits> for Bits {
    type Output = Bits;
    fn bitand(self, rhs: &'a Bits) -> Bits {
        Bits(self.0 & rhs.0)
    }
}

impl<'a> BitAnd<Bits> for &'a Bits {
    type Output = Bits;
    fn bitand(self, rhs: Bits) -> Bits {
        Bits(self.0 & rhs.0)
    }
}

impl<'a, 'b> BitAnd<&'b Bits> for &'a Bits {
    type Output = Bits;
    fn bitand(self, rhs: &'b Bits) -> Bits {
        Bits(self.0 & rhs.0)
    }
}

// ---- BitOr ----

impl BitOr<Bits> for Bits {
    type Output = Bits;
    fn bitor(self, rhs: Bits) -> Bits {
        Bits(self.0 | rhs.0)
    }
}

impl<'a> BitOr<&'a Bits> for Bits {
    type Output = Bits;
    fn bitor(self, rhs: &'a Bits) -> Bits {
        Bits(self.0 | rhs.0)
    }
}

impl<'a> BitOr<Bits> for &'a Bits {
    type Output = Bits;
    fn bitor(self, rhs: Bits) -> Bits {
        Bits(self.0 | rhs.0)
    }
}

impl<'a, 'b> BitOr<&'b Bits> for &'a Bits {
    type Output = Bits;
    fn bitor(self, rhs: &'b Bits) -> Bits {
        Bits(self.0 | rhs.0)
    }
}

// ---- BitXor ----

impl BitXor<Bits> for Bits {
    type Output = Bits;
    fn bitxor(self, rhs: Bits) -> Bits {
        Bits(self.0 ^ rhs.0)
    }
}

impl<'a> BitXor<&'a Bits> for Bits {
    type Output = Bits;
    fn bitxor(self, rhs: &'a Bits) -> Bits {
        Bits(self.0 ^ rhs.0)
    }
}

impl<'a> BitXor<Bits> for &'a Bits {
    type Output = Bits;
    fn bitxor(self, rhs: Bits) -> Bits {
        Bits(self.0 ^ rhs.0)
    }
}

impl<'a, 'b> BitXor<&'b Bits> for &'a Bits {
    type Output = Bits;
    fn bitxor(self, rhs: &'b Bits) -> Bits {
        Bits(self.0 ^ rhs.0)
    }
}

// ---- Not ----

impl Not for Bits {
    type Output = Bits;
    fn not(self) -> Bits {
        Bits(!self.0)
    }
}

impl<'a> Not for &'a Bits {
    type Output = Bits;
    fn not(self) -> Bits {
        Bits(!self.0)
    }
}

// ---- Shl / Shr ----

impl Shl<u32> for Bits {
    type Output = Bits;
    fn shl(self, rhs: u32) -> Bits {
        Bits(self.0 << rhs)
    }
}

impl<'a> Shl<u32> for &'a Bits {
    type Output = Bits;
    fn shl(self, rhs: u32) -> Bits {
        Bits(self.0 << rhs)
    }
}

impl Shr<u32> for Bits {
    type Output = Bits;
    fn shr(self, rhs: u32) -> Bits {
        Bits(self.0 >> rhs)
    }
}

impl<'a> Shr<u32> for &'a Bits {
    type Output = Bits;
    fn shr(self, rhs: u32) -> Bits {
        Bits(self.0 >> rhs)
    }
}

// ---- BitAndAssign ----

impl BitAndAssign<Bits> for Bits {
    fn bitand_assign(&mut self, rhs: Bits) {
        self.0 &= rhs.0;
    }
}

impl<'a> BitAndAssign<&'a Bits> for Bits {
    fn bitand_assign(&mut self, rhs: &'a Bits) {
        self.0 &= rhs.0;
    }
}

// ---- BitOrAssign ----

impl BitOrAssign<Bits> for Bits {
    fn bitor_assign(&mut self, rhs: Bits) {
        self.0 |= rhs.0;
    }
}

impl<'a> BitOrAssign<&'a Bits> for Bits {
    fn bitor_assign(&mut self, rhs: &'a Bits) {
        self.0 |= rhs.0;
    }
}

// ---- BitXorAssign ----

impl BitXorAssign<Bits> for Bits {
    fn bitxor_assign(&mut self, rhs: Bits) {
        self.0 ^= rhs.0;
    }
}

impl<'a> BitXorAssign<&'a Bits> for Bits {
    fn bitxor_assign(&mut self, rhs: &'a Bits) {
        self.0 ^= rhs.0;
    }
}
