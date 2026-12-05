use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not, Shl, Shr};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Bits(pub u64);

impl Bits {
    pub fn new(value: u64) -> Bits {
        Bits(value)
    }
}

macro_rules! impl_bin_ops {
    ($trait:ident, $method:ident, $op:tt) => {
        impl $trait<Bits> for Bits {
            type Output = Bits;
            #[inline]
            fn $method(self, rhs: Bits) -> Bits {
                Bits(self.0 $op rhs.0)
            }
        }

        impl<'a> $trait<&'a Bits> for Bits {
            type Output = Bits;
            #[inline]
            fn $method(self, rhs: &'a Bits) -> Bits {
                Bits(self.0 $op rhs.0)
            }
        }

        impl<'a> $trait<Bits> for &'a Bits {
            type Output = Bits;
            #[inline]
            fn $method(self, rhs: Bits) -> Bits {
                Bits(self.0 $op rhs.0)
            }
        }

        impl<'a, 'b> $trait<&'a Bits> for &'b Bits {
            type Output = Bits;
            #[inline]
            fn $method(self, rhs: &'a Bits) -> Bits {
                Bits(self.0 $op rhs.0)
            }
        }
    };
}

impl_bin_ops!(BitAnd, bitand, &);
impl_bin_ops!(BitOr, bitor, |);
impl_bin_ops!(BitXor, bitxor, ^);

macro_rules! impl_shift_ops {
    ($trait:ident, $method:ident, $op:tt) => {
        impl $trait<u32> for Bits {
            type Output = Bits;
            #[inline]
            fn $method(self, rhs: u32) -> Bits {
                Bits(self.0 $op rhs)
            }
        }

        impl<'a> $trait<u32> for &'a Bits {
            type Output = Bits;
            #[inline]
            fn $method(self, rhs: u32) -> Bits {
                Bits(self.0 $op rhs)
            }
        }
    };
}

impl_shift_ops!(Shl, shl, <<);
impl_shift_ops!(Shr, shr, >>);

impl Not for Bits {
    type Output = Bits;
    #[inline]
    fn not(self) -> Bits {
        Bits(!self.0)
    }
}

impl<'a> Not for &'a Bits {
    type Output = Bits;
    #[inline]
    fn not(self) -> Bits {
        Bits(!self.0)
    }
}

macro_rules! impl_assign_ops {
    ($trait:ident, $method:ident, $op:tt) => {
        impl $trait<Bits> for Bits {
            #[inline]
            fn $method(&mut self, rhs: Bits) {
                self.0 $op rhs.0;
            }
        }

        impl<'a> $trait<&'a Bits> for Bits {
            #[inline]
            fn $method(&mut self, rhs: &'a Bits) {
                self.0 $op rhs.0;
            }
        }
    };
}

impl_assign_ops!(BitAndAssign, bitand_assign, &=);
impl_assign_ops!(BitOrAssign, bitor_assign, |=);
impl_assign_ops!(BitXorAssign, bitxor_assign, ^=);
