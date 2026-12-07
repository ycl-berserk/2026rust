use std::iter::{Product, Sum};
use std::ops::{Add, AddAssign, Mul, MulAssign, Sub, SubAssign};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Default)]
pub struct Scale(pub i64);

impl Scale {
    pub fn new(value: i64) -> Scale {
        Scale(value)
    }
}

macro_rules! impl_bin_op {
    ($trait:ident, $method:ident, $op:tt) => {
        impl $trait for Scale {
            type Output = Scale;
            fn $method(self, rhs: Scale) -> Scale {
                Scale(self.0 $op rhs.0)
            }
        }

        impl<'a> $trait<&'a Scale> for Scale {
            type Output = Scale;
            fn $method(self, rhs: &'a Scale) -> Scale {
                Scale(self.0 $op rhs.0)
            }
        }

        impl<'a> $trait<Scale> for &'a Scale {
            type Output = Scale;
            fn $method(self, rhs: Scale) -> Scale {
                Scale(self.0 $op rhs.0)
            }
        }

        impl<'a, 'b> $trait<&'b Scale> for &'a Scale {
            type Output = Scale;
            fn $method(self, rhs: &'b Scale) -> Scale {
                Scale(self.0 $op rhs.0)
            }
        }
    };
}

impl_bin_op!(Add, add, +);
impl_bin_op!(Sub, sub, -);
impl_bin_op!(Mul, mul, *);

macro_rules! impl_assign_op {
    ($trait:ident, $method:ident, $op:tt) => {
        impl $trait for Scale {
            fn $method(&mut self, rhs: Scale) {
                self.0 $op rhs.0;
            }
        }

        impl<'a> $trait<&'a Scale> for Scale {
            fn $method(&mut self, rhs: &'a Scale) {
                self.0 $op rhs.0;
            }
        }
    };
}

impl_assign_op!(AddAssign, add_assign, +=);
impl_assign_op!(SubAssign, sub_assign, -=);
impl_assign_op!(MulAssign, mul_assign, *=);

impl Sum for Scale {
    fn sum<I: Iterator<Item = Scale>>(iter: I) -> Scale {
        iter.fold(Scale(0), |acc, x| Scale(acc.0 + x.0))
    }
}

impl<'a> Sum<&'a Scale> for Scale {
    fn sum<I: Iterator<Item = &'a Scale>>(iter: I) -> Scale {
        iter.fold(Scale(0), |acc, x| Scale(acc.0 + x.0))
    }
}

impl Product for Scale {
    fn product<I: Iterator<Item = Scale>>(iter: I) -> Scale {
        iter.fold(Scale(1), |acc, x| Scale(acc.0 * x.0))
    }
}

impl<'a> Product<&'a Scale> for Scale {
    fn product<I: Iterator<Item = &'a Scale>>(iter: I) -> Scale {
        iter.fold(Scale(1), |acc, x| Scale(acc.0 * x.0))
    }
}
