use std::iter::{FromIterator, Product, Sum};
use std::ops::{Add, AddAssign, Mul, MulAssign};
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

pub fn recover_and_downgrade<'a, T, F>(lock: &'a RwLock<T>, update: F) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut guard = match lock.write() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    update(&mut *guard);
    RwLockWriteGuard::downgrade(guard)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Acc(pub i64);

macro_rules! binop {
    ($trait:ident, $method:ident, $op:tt) => {
        impl $trait for Acc {
            type Output = Acc;
            fn $method(self, rhs: Acc) -> Acc {
                Acc(self.0 $op rhs.0)
            }
        }
        impl $trait<&Acc> for Acc {
            type Output = Acc;
            fn $method(self, rhs: &Acc) -> Acc {
                Acc(self.0 $op rhs.0)
            }
        }
        impl $trait<Acc> for &Acc {
            type Output = Acc;
            fn $method(self, rhs: Acc) -> Acc {
                Acc(self.0 $op rhs.0)
            }
        }
        impl $trait<&Acc> for &Acc {
            type Output = Acc;
            fn $method(self, rhs: &Acc) -> Acc {
                Acc(self.0 $op rhs.0)
            }
        }
    };
}

binop!(Add, add, +);
binop!(Mul, mul, *);

impl AddAssign for Acc {
    fn add_assign(&mut self, rhs: Acc) {
        self.0 += rhs.0;
    }
}
impl AddAssign<&Acc> for Acc {
    fn add_assign(&mut self, rhs: &Acc) {
        self.0 += rhs.0;
    }
}
impl MulAssign for Acc {
    fn mul_assign(&mut self, rhs: Acc) {
        self.0 *= rhs.0;
    }
}
impl MulAssign<&Acc> for Acc {
    fn mul_assign(&mut self, rhs: &Acc) {
        self.0 *= rhs.0;
    }
}

impl Sum for Acc {
    fn sum<I: Iterator<Item = Acc>>(iter: I) -> Acc {
        iter.fold(Acc(0), |acc, v| acc + v)
    }
}
impl<'a> Sum<&'a Acc> for Acc {
    fn sum<I: Iterator<Item = &'a Acc>>(iter: I) -> Acc {
        iter.fold(Acc(0), |acc, v| acc + v)
    }
}

impl Product for Acc {
    fn product<I: Iterator<Item = Acc>>(iter: I) -> Acc {
        iter.fold(Acc(1), |acc, v| acc * v)
    }
}
impl<'a> Product<&'a Acc> for Acc {
    fn product<I: Iterator<Item = &'a Acc>>(iter: I) -> Acc {
        iter.fold(Acc(1), |acc, v| acc * v)
    }
}

impl FromIterator<i64> for Acc {
    fn from_iter<I: IntoIterator<Item = i64>>(iter: I) -> Acc {
        Acc(iter.into_iter().sum())
    }
}
impl<'a> FromIterator<&'a i64> for Acc {
    fn from_iter<I: IntoIterator<Item = &'a i64>>(iter: I) -> Acc {
        Acc(iter.into_iter().copied().sum())
    }
}
