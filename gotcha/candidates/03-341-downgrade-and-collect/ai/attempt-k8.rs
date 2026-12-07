use std::iter::{FromIterator, Product, Sum};
use std::ops::{Add, AddAssign, Mul, MulAssign};
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut wg = lock.write().unwrap_or_else(PoisonError::into_inner);
    update(&mut *wg);
    RwLockWriteGuard::downgrade(wg)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Acc(pub i64);

impl Add for Acc {
    type Output = Acc;
    fn add(self, rhs: Acc) -> Acc {
        Acc(self.0.wrapping_add(rhs.0))
    }
}

impl<'a> Add<&'a Acc> for Acc {
    type Output = Acc;
    fn add(self, rhs: &'a Acc) -> Acc {
        Acc(self.0.wrapping_add(rhs.0))
    }
}

impl<'a> Add<Acc> for &'a Acc {
    type Output = Acc;
    fn add(self, rhs: Acc) -> Acc {
        Acc(self.0.wrapping_add(rhs.0))
    }
}

impl<'a, 'b> Add<&'b Acc> for &'a Acc {
    type Output = Acc;
    fn add(self, rhs: &'b Acc) -> Acc {
        Acc(self.0.wrapping_add(rhs.0))
    }
}

impl Mul for Acc {
    type Output = Acc;
    fn mul(self, rhs: Acc) -> Acc {
        Acc(self.0.wrapping_mul(rhs.0))
    }
}

impl<'a> Mul<&'a Acc> for Acc {
    type Output = Acc;
    fn mul(self, rhs: &'a Acc) -> Acc {
        Acc(self.0.wrapping_mul(rhs.0))
    }
}

impl<'a> Mul<Acc> for &'a Acc {
    type Output = Acc;
    fn mul(self, rhs: Acc) -> Acc {
        Acc(self.0.wrapping_mul(rhs.0))
    }
}

impl<'a, 'b> Mul<&'b Acc> for &'a Acc {
    type Output = Acc;
    fn mul(self, rhs: &'b Acc) -> Acc {
        Acc(self.0.wrapping_mul(rhs.0))
    }
}

impl AddAssign for Acc {
    fn add_assign(&mut self, rhs: Acc) {
        self.0 = self.0.wrapping_add(rhs.0);
    }
}

impl<'a> AddAssign<&'a Acc> for Acc {
    fn add_assign(&mut self, rhs: &'a Acc) {
        self.0 = self.0.wrapping_add(rhs.0);
    }
}

impl MulAssign for Acc {
    fn mul_assign(&mut self, rhs: Acc) {
        self.0 = self.0.wrapping_mul(rhs.0);
    }
}

impl<'a> MulAssign<&'a Acc> for Acc {
    fn mul_assign(&mut self, rhs: &'a Acc) {
        self.0 = self.0.wrapping_mul(rhs.0);
    }
}

impl Sum for Acc {
    fn sum<I: Iterator<Item = Acc>>(iter: I) -> Acc {
        iter.fold(Acc(0), |a, b| a + b)
    }
}

impl<'a> Sum<&'a Acc> for Acc {
    fn sum<I: Iterator<Item = &'a Acc>>(iter: I) -> Acc {
        iter.fold(Acc(0), |a, b| a + b)
    }
}

impl Product for Acc {
    fn product<I: Iterator<Item = Acc>>(iter: I) -> Acc {
        iter.fold(Acc(1), |a, b| a * b)
    }
}

impl<'a> Product<&'a Acc> for Acc {
    fn product<I: Iterator<Item = &'a Acc>>(iter: I) -> Acc {
        iter.fold(Acc(1), |a, b| a * b)
    }
}

impl FromIterator<i64> for Acc {
    fn from_iter<I: IntoIterator<Item = i64>>(iter: I) -> Acc {
        Acc(iter.into_iter().fold(0i64, |a, b| a.wrapping_add(b)))
    }
}

impl<'a> FromIterator<&'a i64> for Acc {
    fn from_iter<I: IntoIterator<Item = &'a i64>>(iter: I) -> Acc {
        Acc(iter.into_iter().fold(0i64, |a, b| a.wrapping_add(*b)))
    }
}
