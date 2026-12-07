use std::iter::{FromIterator, Product, Sum};
use std::ops::{Add, AddAssign, Mul, MulAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Acc(pub i64);

impl Acc {
    pub fn new(value: i64) -> Acc {
        Acc(value)
    }
}

impl Add for Acc {
    type Output = Acc;
    fn add(self, rhs: Acc) -> Acc {
        Acc(self.0 + rhs.0)
    }
}

impl<'a> Add<&'a Acc> for Acc {
    type Output = Acc;
    fn add(self, rhs: &'a Acc) -> Acc {
        Acc(self.0 + rhs.0)
    }
}

impl<'a> Add<Acc> for &'a Acc {
    type Output = Acc;
    fn add(self, rhs: Acc) -> Acc {
        Acc(self.0 + rhs.0)
    }
}

impl<'a, 'b> Add<&'b Acc> for &'a Acc {
    type Output = Acc;
    fn add(self, rhs: &'b Acc) -> Acc {
        Acc(self.0 + rhs.0)
    }
}

impl Mul for Acc {
    type Output = Acc;
    fn mul(self, rhs: Acc) -> Acc {
        Acc(self.0 * rhs.0)
    }
}

impl<'a> Mul<&'a Acc> for Acc {
    type Output = Acc;
    fn mul(self, rhs: &'a Acc) -> Acc {
        Acc(self.0 * rhs.0)
    }
}

impl<'a> Mul<Acc> for &'a Acc {
    type Output = Acc;
    fn mul(self, rhs: Acc) -> Acc {
        Acc(self.0 * rhs.0)
    }
}

impl<'a, 'b> Mul<&'b Acc> for &'a Acc {
    type Output = Acc;
    fn mul(self, rhs: &'b Acc) -> Acc {
        Acc(self.0 * rhs.0)
    }
}

impl AddAssign for Acc {
    fn add_assign(&mut self, rhs: Acc) {
        self.0 += rhs.0;
    }
}

impl<'a> AddAssign<&'a Acc> for Acc {
    fn add_assign(&mut self, rhs: &'a Acc) {
        self.0 += rhs.0;
    }
}

impl MulAssign for Acc {
    fn mul_assign(&mut self, rhs: Acc) {
        self.0 *= rhs.0;
    }
}

impl<'a> MulAssign<&'a Acc> for Acc {
    fn mul_assign(&mut self, rhs: &'a Acc) {
        self.0 *= rhs.0;
    }
}

impl Sum for Acc {
    fn sum<I: Iterator<Item = Acc>>(iter: I) -> Acc {
        iter.fold(Acc(0), Add::add)
    }
}

impl<'a> Sum<&'a Acc> for Acc {
    fn sum<I: Iterator<Item = &'a Acc>>(iter: I) -> Acc {
        iter.fold(Acc(0), |acc, x| acc + x)
    }
}

impl Product for Acc {
    fn product<I: Iterator<Item = Acc>>(iter: I) -> Acc {
        iter.fold(Acc(1), Mul::mul)
    }
}

impl<'a> Product<&'a Acc> for Acc {
    fn product<I: Iterator<Item = &'a Acc>>(iter: I) -> Acc {
        iter.fold(Acc(1), |acc, x| acc * x)
    }
}

impl FromIterator<i64> for Acc {
    fn from_iter<I: IntoIterator<Item = i64>>(iter: I) -> Acc {
        iter.into_iter().fold(Acc(0), |acc, x| acc + Acc(x))
    }
}

impl<'a> FromIterator<&'a i64> for Acc {
    fn from_iter<I: IntoIterator<Item = &'a i64>>(iter: I) -> Acc {
        iter.into_iter().fold(Acc(0), |acc, x| acc + Acc(*x))
    }
}
