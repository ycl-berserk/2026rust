//! 二维向量及其完整的运算符重载。

use std::ops::{
    Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign, Sum,
};

/// 二维向量 `(x, y)`。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    /// 创建一个新的二维向量。
    pub fn new(x: f64, y: f64) -> Vec2 {
        Vec2 { x, y }
    }

    /// 零向量 `(0.0, 0.0)`，用于求和的初始值。
    fn zero() -> Vec2 {
        Vec2::new(0.0, 0.0)
    }
}

// ---------------------------------------------------------------------------
// 1. 加法：Vec2 + Vec2、Vec2 + &Vec2、&Vec2 + Vec2、&Vec2 + &Vec2
// ---------------------------------------------------------------------------

impl Add<Vec2> for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<'a> Add<&'a Vec2> for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: &'a Vec2) -> Vec2 {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<'a> Add<Vec2> for &'a Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<'a, 'b> Add<&'b Vec2> for &'a Vec2 {
    type Output = Vec2;

    fn add(self, rhs: &'b Vec2) -> Vec2 {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

// ---------------------------------------------------------------------------
// 2. 减法：Vec2 - Vec2、Vec2 - &Vec2、&Vec2 - Vec2、&Vec2 - &Vec2
// ---------------------------------------------------------------------------

impl Sub<Vec2> for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl<'a> Sub<&'a Vec2> for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: &'a Vec2) -> Vec2 {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl<'a> Sub<Vec2> for &'a Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl<'a, 'b> Sub<&'b Vec2> for &'a Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: &'b Vec2) -> Vec2 {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

// ---------------------------------------------------------------------------
// 3. 数乘：Vec2 * f64、&Vec2 * f64
// ---------------------------------------------------------------------------

impl Mul<f64> for Vec2 {
    type Output = Vec2;

    fn mul(self, rhs: f64) -> Vec2 {
        Vec2::new(self.x * rhs, self.y * rhs)
    }
}

impl<'a> Mul<f64> for &'a Vec2 {
    type Output = Vec2;

    fn mul(self, rhs: f64) -> Vec2 {
        Vec2::new(self.x * rhs, self.y * rhs)
    }
}

// ---------------------------------------------------------------------------
// 4. 取负：-Vec2、-&Vec2
// ---------------------------------------------------------------------------

impl Neg for Vec2 {
    type Output = Vec2;

    fn neg(self) -> Vec2 {
        Vec2::new(-self.x, -self.y)
    }
}

impl<'a> Neg for &'a Vec2 {
    type Output = Vec2;

    fn neg(self) -> Vec2 {
        Vec2::new(-self.x, -self.y)
    }
}

// ---------------------------------------------------------------------------
// 5. 求和：Iterator<Item = Vec2> / Iterator<Item = &Vec2>
// ---------------------------------------------------------------------------

impl Sum<Vec2> for Vec2 {
    fn sum<I: Iterator<Item = Vec2>>(iter: I) -> Vec2 {
        iter.fold(Vec2::zero(), Add::add)
    }
}

impl<'a> Sum<&'a Vec2> for Vec2 {
    fn sum<I: Iterator<Item = &'a Vec2>>(iter: I) -> Vec2 {
        iter.fold(Vec2::zero(), |acc, v| acc + v)
    }
}

// ---------------------------------------------------------------------------
// 6. AddAssign：Vec2 += Vec2、Vec2 += &Vec2
// ---------------------------------------------------------------------------

impl AddAssign<Vec2> for Vec2 {
    fn add_assign(&mut self, rhs: Vec2) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl<'a> AddAssign<&'a Vec2> for Vec2 {
    fn add_assign(&mut self, rhs: &'a Vec2) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

// ---------------------------------------------------------------------------
// 7. SubAssign：Vec2 -= Vec2、Vec2 -= &Vec2
// ---------------------------------------------------------------------------

impl SubAssign<Vec2> for Vec2 {
    fn sub_assign(&mut self, rhs: Vec2) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl<'a> SubAssign<&'a Vec2> for Vec2 {
    fn sub_assign(&mut self, rhs: &'a Vec2) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

// ---------------------------------------------------------------------------
// 8. MulAssign：Vec2 *= f64
// ---------------------------------------------------------------------------

impl MulAssign<f64> for Vec2 {
    fn mul_assign(&mut self, rhs: f64) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

// ---------------------------------------------------------------------------
// 9. 标量在左：f64 * Vec2
// ---------------------------------------------------------------------------

impl Mul<Vec2> for f64 {
    type Output = Vec2;

    fn mul(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self * rhs.x, self * rhs.y)
    }
}
