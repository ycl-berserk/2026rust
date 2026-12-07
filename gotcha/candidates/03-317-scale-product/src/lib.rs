use std::iter::{Product, Sum};
use std::ops::{Add, AddAssign, Mul, MulAssign};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scale(pub i64);

impl Scale {
    pub fn new(value: i64) -> Scale {
        Scale(value)
    }
}

macro_rules! binop {
    ($trait:ident, $method:ident, $op:tt) => {
        impl $trait for Scale {
            type Output = Scale;
            fn $method(self, rhs: Scale) -> Scale {
                Scale(self.0 $op rhs.0)
            }
        }
        impl $trait<&Scale> for Scale {
            type Output = Scale;
            fn $method(self, rhs: &Scale) -> Scale {
                Scale(self.0 $op rhs.0)
            }
        }
        impl $trait<Scale> for &Scale {
            type Output = Scale;
            fn $method(self, rhs: Scale) -> Scale {
                Scale(self.0 $op rhs.0)
            }
        }
        impl $trait<&Scale> for &Scale {
            type Output = Scale;
            fn $method(self, rhs: &Scale) -> Scale {
                Scale(self.0 $op rhs.0)
            }
        }
    };
}

binop!(Add, add, +);
binop!(Mul, mul, *);

impl AddAssign for Scale {
    fn add_assign(&mut self, rhs: Scale) {
        self.0 += rhs.0;
    }
}
impl AddAssign<&Scale> for Scale {
    fn add_assign(&mut self, rhs: &Scale) {
        self.0 += rhs.0;
    }
}
impl MulAssign for Scale {
    fn mul_assign(&mut self, rhs: Scale) {
        self.0 *= rhs.0;
    }
}
impl MulAssign<&Scale> for Scale {
    fn mul_assign(&mut self, rhs: &Scale) {
        self.0 *= rhs.0;
    }
}

impl Sum for Scale {
    fn sum<I: Iterator<Item = Scale>>(iter: I) -> Scale {
        iter.fold(Scale(0), |acc, v| acc + v)
    }
}
impl<'a> Sum<&'a Scale> for Scale {
    fn sum<I: Iterator<Item = &'a Scale>>(iter: I) -> Scale {
        iter.fold(Scale(0), |acc, v| acc + v)
    }
}

impl Product for Scale {
    fn product<I: Iterator<Item = Scale>>(iter: I) -> Scale {
        iter.fold(Scale(1), |acc, v| acc * v)
    }
}
impl<'a> Product<&'a Scale> for Scale {
    fn product<I: Iterator<Item = &'a Scale>>(iter: I) -> Scale {
        iter.fold(Scale(1), |acc, v| acc * v)
    }
}
