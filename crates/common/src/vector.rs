use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Vector2 {
    pub x: i64,
    pub y: i64,
}

impl Vector2 {
    pub const fn new(x: i64, y: i64) -> Self {
        Vector2 { x, y }
    }

    #[must_use]
    pub const fn zero() -> Self {
        Vector2 { x: 0, y: 0 }
    }

    #[must_use]
    pub const fn is_zero(&self) -> bool {
        self.x == 0 && self.y == 0
    }

    #[must_use]
    pub const fn rotate_cw(&self) -> Self {
        Self::new(-self.y, self.x)
    }

    #[must_use]
    pub const fn rotate_ccw(&self) -> Self {
        Self::new(self.y, -self.x)
    }

    #[must_use]
    pub fn reflect_x(&self) -> Self {
        Self::new(self.x, -self.y)
    }

    #[must_use]
    pub fn reflect_y(&self) -> Self {
        Self::new(-self.x, self.y)
    }

    #[must_use]
    pub const fn length_squared(&self) -> u128 {
        (self.x.unsigned_abs() as u128).pow(2) + (self.y.unsigned_abs() as u128).pow(2)
    }

    #[must_use]
    pub fn length(&self) -> f64 {
        f64::sqrt(self.length_squared() as f64)
    }

    #[must_use]
    pub const fn manhattan_length(&self) -> i64 {
        self.x.abs() + self.y.abs()
    }

    #[must_use]
    pub const fn dot(&self, other: Self) -> i64 {
        self.x * other.x + self.y * other.y
    }

    #[must_use]
    pub const fn cross(&self, other: Self) -> i64 {
        self.x * other.y - self.y * other.x
    }
}

impl Add for Vector2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Vector2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<i64> for Vector2 {
    type Output = Self;

    fn mul(self, rhs: i64) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl Neg for Vector2 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::new(-self.x, -self.y)
    }
}

impl AddAssign for Vector2 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl SubAssign for Vector2 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl MulAssign<i64> for Vector2 {
    fn mul_assign(&mut self, rhs: i64) {
        *self = *self * rhs;
    }
}
