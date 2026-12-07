use std::ops::{
    BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not, Shl, Shr,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bits(pub u64);

impl Bits {
    pub fn new(value: u64) -> Bits {
        Bits(value)
    }
}

macro_rules! bin_op_impls {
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

        impl<'a, 'b> $trait<&'b Bits> for &'a Bits {
            type Output = Bits;
            #[inline]
            fn $method(self, rhs: &'b Bits) -> Bits {
                Bits(self.0 $op rhs.0)
            }
        }
    };
}

bin_op_impls!(BitAnd, bitand, &);
bin_op_impls!(BitOr, bitor, |);
bin_op_impls!(BitXor, bitxor, ^);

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

macro_rules! shift_impls {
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

shift_impls!(Shl, shl, <<);
shift_impls!(Shr, shr, >>);

macro_rules! assign_impls {
    ($trait:ident, $method:ident, $op:tt) => {
        impl $trait<Bits> for Bits {
            #[inline]
            fn $method(&mut self, rhs: Bits) {
                self.0 = self.0 $op rhs.0;
            }
        }

        impl<'a> $trait<&'a Bits> for Bits {
            #[inline]
            fn $method(&mut self, rhs: &'a Bits) {
                self.0 = self.0 $op rhs.0;
            }
        }

        impl<'a> $trait<Bits> for &'a mut Bits {
            #[inline]
            fn $method(&mut self, rhs: Bits) {
                self.0 = self.0 $op rhs.0;
            }
        }

        impl<'a, 'b> $trait<&'b Bits> for &'a mut Bits {
            #[inline]
            fn $method(&mut self, rhs: &'b Bits) {
                self.0 = self.0 $op rhs.0;
            }
        }
    };
}

assign_impls!(BitAndAssign, bitand_assign, &);
assign_impls!(BitOrAssign, bitor_assign, |);
assign_impls!(BitXorAssign, bitxor_assign, ^);
