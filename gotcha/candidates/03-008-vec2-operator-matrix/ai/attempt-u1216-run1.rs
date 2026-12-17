//! 二维向量 `Vec2` 及其完整的运算符重载。
//!
//! 实现列表：
//! * `Add`：`Vec2 + Vec2`、`Vec2 + &Vec2`、`&Vec2 + Vec2`、`&Vec2 + &Vec2`
//! * `Sub`：`Vec2 - Vec2`、`Vec2 - &Vec2`、`&Vec2 - Vec2`、`&Vec2 - &Vec2`
//! * `Mul<f64>`：`Vec2 * f64`、`&Vec2 * f64`
//! * `Neg`：`-Vec2`、`-&Vec2`
//! * `Sum`：`Iterator<Item = Vec2>` 与 `Iterator<Item = &Vec2>`
//! * `AddAssign` / `SubAssign`：`Vec2 +=|-= Vec2`、`Vec2 +=|-= &Vec2`
//! * `MulAssign<f64>`：`Vec2 *= f64`
//! * 标量左乘：`f64 * Vec2`

use std::iter::Sum;
use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// 二维向量（`f64` 分量）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    /// 构造一个二维向量。
    pub fn new(x: f64, y: f64) -> Vec2 {
        Vec2 { x, y }
    }
}

// ---------------------------------------------------------------------------
// 加法
// ---------------------------------------------------------------------------

impl Add<Vec2> for Vec2 {
    type Output = Vec2;

    #[inline]
    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<'a> Add<&'a Vec2> for Vec2 {
    type Output = Vec2;

    #[inline]
    fn add(self, rhs: &'a Vec2) -> Vec2 {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<'a> Add<Vec2> for &'a Vec2 {
    type Output = Vec2;

    #[inline]
    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<'a, 'b> Add<&'b Vec2> for &'a Vec2 {
    type Output = Vec2;

    #[inline]
    fn add(self, rhs: &'b Vec2) -> Vec2 {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

// ---------------------------------------------------------------------------
// 减法
// ---------------------------------------------------------------------------

impl Sub<Vec2> for Vec2 {
    type Output = Vec2;

    #[inline]
    fn sub(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl<'a> Sub<&'a Vec2> for Vec2 {
    type Output = Vec2;

    #[inline]
    fn sub(self, rhs: &'a Vec2) -> Vec2 {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl<'a> Sub<Vec2> for &'a Vec2 {
    type Output = Vec2;

    #[inline]
    fn sub(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl<'a, 'b> Sub<&'b Vec2> for &'a Vec2 {
    type Output = Vec2;

    #[inline]
    fn sub(self, rhs: &'b Vec2) -> Vec2 {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

// ---------------------------------------------------------------------------
// 数乘（向量在左）
// ---------------------------------------------------------------------------

impl Mul<f64> for Vec2 {
    type Output = Vec2;

    #[inline]
    fn mul(self, rhs: f64) -> Vec2 {
        Vec2::new(self.x * rhs, self.y * rhs)
    }
}

impl<'a> Mul<f64> for &'a Vec2 {
    type Output = Vec2;

    #[inline]
    fn mul(self, rhs: f64) -> Vec2 {
        Vec2::new(self.x * rhs, self.y * rhs)
    }
}

// 额外便利形式：`Vec2 * &f64`、`&Vec2 * &f64`
impl<'a> Mul<&'a f64> for Vec2 {
    type Output = Vec2;

    #[inline]
    fn mul(self, rhs: &'a f64) -> Vec2 {
        Vec2::new(self.x * *rhs, self.y * *rhs)
    }
}

impl<'a, 'b> Mul<&'b f64> for &'a Vec2 {
    type Output = Vec2;

    #[inline]
    fn mul(self, rhs: &'b f64) -> Vec2 {
        Vec2::new(self.x * *rhs, self.y * *rhs)
    }
}

// ---------------------------------------------------------------------------
// 数乘（标量在左）：`f64 * Vec2`
// ---------------------------------------------------------------------------

impl Mul<Vec2> for f64 {
    type Output = Vec2;

    #[inline]
    fn mul(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self * rhs.x, self * rhs.y)
    }
}

// 额外便利形式：`f64 * &Vec2`、`&f64 * Vec2`
impl<'a> Mul<&'a Vec2> for f64 {
    type Output = Vec2;

    #[inline]
    fn mul(self, rhs: &'a Vec2) -> Vec2 {
        Vec2::new(self * rhs.x, self * rhs.y)
    }
}

impl<'a> Mul<Vec2> for &'a f64 {
    type Output = Vec2;

    #[inline]
    fn mul(self, rhs: Vec2) -> Vec2 {
        Vec2::new(*self * rhs.x, *self * rhs.y)
    }
}

// ---------------------------------------------------------------------------
// 取负
// ---------------------------------------------------------------------------

impl Neg for Vec2 {
    type Output = Vec2;

    #[inline]
    fn neg(self) -> Vec2 {
        Vec2::new(-self.x, -self.y)
    }
}

impl<'a> Neg for &'a Vec2 {
    type Output = Vec2;

    #[inline]
    fn neg(self) -> Vec2 {
        Vec2::new(-self.x, -self.y)
    }
}

// ---------------------------------------------------------------------------
// 复合赋值
// ---------------------------------------------------------------------------

impl AddAssign<Vec2> for Vec2 {
    #[inline]
    fn add_assign(&mut self, rhs: Vec2) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl<'a> AddAssign<&'a Vec2> for Vec2 {
    #[inline]
    fn add_assign(&mut self, rhs: &'a Vec2) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl SubAssign<Vec2> for Vec2 {
    #[inline]
    fn sub_assign(&mut self, rhs: Vec2) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl<'a> SubAssign<&'a Vec2> for Vec2 {
    #[inline]
    fn sub_assign(&mut self, rhs: &'a Vec2) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl MulAssign<f64> for Vec2 {
    #[inline]
    fn mul_assign(&mut self, rhs: f64) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

// ---------------------------------------------------------------------------
// 求和：`iter.sum::<Vec2>()`
// ---------------------------------------------------------------------------

impl Sum<Vec2> for Vec2 {
    fn sum<I: Iterator<Item = Vec2>>(iter: I) -> Vec2 {
        iter.fold(Vec2 { x: 0.0, y: 0.0 }, |acc, v| acc + v)
    }
}

impl<'a> Sum<&'a Vec2> for Vec2 {
    fn sum<I: Iterator<Item = &'a Vec2>>(iter: I) -> Vec2 {
        iter.fold(Vec2 { x: 0.0, y: 0.0 }, |acc, v| acc + v)
    }
}
