use crate::ConversionError;
use crate::geometry::coordinates::{Coordinate, parse_coordinates, parse_coordinates_sep};

use crate::numeric::SquaredLength;
use num_traits::{Signed, ToPrimitive, Zero};
use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};
use std::str::FromStr;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Vector2<T = i64> {
    pub x: T,
    pub y: T,
}

impl<T> Vector2<T> {
    #[must_use]
    pub const fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Zero> Vector2<T> {
    #[must_use]
    pub fn zero() -> Self {
        Self::new(T::zero(), T::zero())
    }

    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.x.is_zero() && self.y.is_zero()
    }
}

impl<T: Copy + Neg<Output = T>> Vector2<T> {
    #[must_use]
    pub fn rotate_cw(&self) -> Self {
        Self::new(-self.y, self.x)
    }

    #[must_use]
    pub fn rotate_ccw(&self) -> Self {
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
}

impl<T> Vector2<T>
where
    T: Copy + Mul<Output = T> + Add<Output = T>,
{
    #[must_use]
    pub fn dot(&self, other: Self) -> T {
        self.x * other.x + self.y * other.y
    }
}

impl<T> Vector2<T>
where
    T: Copy + Mul<Output = T> + Sub<Output = T>,
{
    #[must_use]
    pub fn cross(&self, other: Self) -> T {
        self.x * other.y - self.y * other.x
    }
}

impl<T: Copy + SquaredLength> Vector2<T> {
    #[must_use]
    pub fn length_squared(&self) -> T::Output {
        T::squared_length(self.x, self.y)
    }
}

impl<T: ToPrimitive> Vector2<T> {
    #[must_use]
    pub fn length(&self) -> f64 {
        let x = self.x.to_f64().expect("Invalid coordinate");
        let y = self.y.to_f64().expect("Invalid coordinate");

        x.hypot(y)
    }
}

impl<T: Copy + Signed> Vector2<T> {
    #[must_use]
    pub fn manhattan_length(&self) -> T {
        self.x.abs() + self.y.abs()
    }
}
impl<T: Add<Output = T>> Add for Vector2<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<T: Sub<Output = T>> Sub for Vector2<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl<T: Neg<Output = T>> Neg for Vector2<T> {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

impl<T: Copy + Mul<Output = T>> Mul<T> for Vector2<T> {
    type Output = Self;

    fn mul(self, rhs: T) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl<T: AddAssign> AddAssign for Vector2<T> {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl<T: SubAssign> SubAssign for Vector2<T> {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl<T: Copy + MulAssign> MulAssign<T> for Vector2<T> {
    fn mul_assign(&mut self, rhs: T) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl<T: FromStr> Coordinate for Vector2<T> {
    fn from_str_sep(input: &str, sep: &str) -> Result<Self, ConversionError> {
        parse_coordinates_sep(input, sep).map(Self::from)
    }
    fn from_str_pair(x: &str, y: &str) -> Result<Self, ConversionError> {
        parse_coordinates(x, y).map(Self::from)
    }
    fn from_str_pairs((x, y): (&str, &str)) -> Result<Self, ConversionError> {
        Self::from_str_pair(x, y)
    }
}

impl<T: FromStr> FromStr for Vector2<T> {
    type Err = ConversionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_str_sep(s, ",")
    }
}

impl<T> From<(T, T)> for Vector2<T> {
    fn from((x, y): (T, T)) -> Self {
        Self::new(x, y)
    }
}

impl<T> Vector2<T> {
    pub fn try_cast<U>(self) -> Result<Vector2<U>, T::Error>
    where
        T: TryInto<U>,
    {
        Ok(Vector2::new(self.x.try_into()?, self.y.try_into()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn should_calculate_integer_squared_length() {
        let vector = Vector2::<i64>::new(3, 4);

        assert_eq!(vector.length_squared(), 25u128);
    }

    #[test]
    fn should_calculate_float_squared_length() {
        let vector = Vector2::<f64>::new(1.5, 2.0);

        assert_eq!(vector.length_squared(), 6.25);
    }

    #[test]
    fn should_calculate_large_squared_length() {
        let vector = Vector2::new(i64::MIN, 0);

        assert_eq!(vector.length_squared(), 1u128 << 126);
    }

    #[test]
    fn should_calculate_float_length() {
        let vector = Vector2::<f64>::new(3.0, 4.0);

        assert!((vector.length() - 5.0).abs() < f64::EPSILON);
    }

    #[test]
    fn should_calculate_dot_product() {
        let a = Vector2::<i32>::new(2, 3);
        let b = Vector2::<i32>::new(4, 5);

        assert_eq!(a.dot(b), 23);
    }

    #[test]
    fn should_calculate_cross_product() {
        let a = Vector2::<i32>::new(1, 0);
        let b = Vector2::<i32>::new(0, 1);

        assert_eq!(a.cross(b), 1);
        assert_eq!(b.cross(a), -1);
    }

    #[test]
    fn should_multiply_float_vector() {
        let vector = Vector2::<f64>::new(2.0, 4.0);

        assert_eq!(vector * 0.5, Vector2::new(1.0, 2.0));
    }

    #[test]
    fn should_cast_unsigned_vector_to_signed() {
        let vector = Vector2::<usize>::new(10, 20);

        assert_eq!(vector.try_cast::<i64>().unwrap(), Vector2::new(10, 20),);
    }

    #[test]
    fn should_reject_negative_coordinate_to_unsigned() {
        let vector = Vector2::<i64>::new(-1, 20);

        assert!(vector.try_cast::<usize>().is_err());
    }

    #[test]
    fn should_reject_coordinate_overflow() {
        let vector = Vector2::<i64>::new(256, 20);

        assert!(vector.try_cast::<u8>().is_err());
    }

    #[test]
    fn should_reject_second_coordinate_overflow() {
        let vector = Vector2::<i64>::new(20, 256);

        assert!(vector.try_cast::<u8>().is_err());
    }

    #[test]
    fn should_cast_vector_to_same_type() {
        let vector = Vector2::<i64>::new(-10, 20);

        assert_eq!(vector.try_cast::<i64>().unwrap(), vector);
    }
}
