use std::ops::{
    BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not, Shl, Shr,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bits(pub u64);

impl Bits {
    pub fn new(value: u64) -> Bits {
        Bits(value)
    }
}

macro_rules! bit_binop {
    ($trait:ident, $method:ident, $op:tt) => {
        impl $trait for Bits {
            type Output = Bits;
            fn $method(self, rhs: Bits) -> Bits {
                Bits(self.0 $op rhs.0)
            }
        }
        impl $trait<&Bits> for Bits {
            type Output = Bits;
            fn $method(self, rhs: &Bits) -> Bits {
                Bits(self.0 $op rhs.0)
            }
        }
        impl $trait<Bits> for &Bits {
            type Output = Bits;
            fn $method(self, rhs: Bits) -> Bits {
                Bits(self.0 $op rhs.0)
            }
        }
        impl $trait<&Bits> for &Bits {
            type Output = Bits;
            fn $method(self, rhs: &Bits) -> Bits {
                Bits(self.0 $op rhs.0)
            }
        }
    };
}

macro_rules! bit_assign {
    ($trait:ident, $method:ident, $op:tt) => {
        impl $trait for Bits {
            fn $method(&mut self, rhs: Bits) {
                self.0 = self.0 $op rhs.0;
            }
        }
        impl $trait<&Bits> for Bits {
            fn $method(&mut self, rhs: &Bits) {
                self.0 = self.0 $op rhs.0;
            }
        }
    };
}

bit_binop!(BitAnd, bitand, &);
bit_binop!(BitOr, bitor, |);
bit_binop!(BitXor, bitxor, ^);
bit_assign!(BitAndAssign, bitand_assign, &);
bit_assign!(BitOrAssign, bitor_assign, |);
bit_assign!(BitXorAssign, bitxor_assign, ^);

impl Not for Bits {
    type Output = Bits;
    fn not(self) -> Bits {
        Bits(!self.0)
    }
}
impl Not for &Bits {
    type Output = Bits;
    fn not(self) -> Bits {
        Bits(!self.0)
    }
}

impl Shl<u32> for Bits {
    type Output = Bits;
    fn shl(self, rhs: u32) -> Bits {
        Bits(self.0 << rhs)
    }
}
impl Shl<u32> for &Bits {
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
impl Shr<u32> for &Bits {
    type Output = Bits;
    fn shr(self, rhs: u32) -> Bits {
        Bits(self.0 >> rhs)
    }
}
