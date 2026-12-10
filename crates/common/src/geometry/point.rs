use crate::ConversionError;
use crate::geometry::coordinates::{Coordinate, parse_coordinates, parse_coordinates_sep};
use crate::geometry::vector::Vector2;
use crate::numeric::Midpoint;
use num_traits::{Signed, Zero};
use std::fmt::{Display, Formatter};
use std::ops::{Add, AddAssign, Neg, Sub, SubAssign};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point<T = i64> {
    pub x: T,
    pub y: T,
}

impl<T> Point<T> {
    #[must_use]
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Zero> Point<T> {
    /// Origin point
    #[must_use]
    pub fn origin() -> Self {
        Self::new(T::zero(), T::zero())
    }
}

impl<T: Copy + Signed> Point<T> {
    /// Manhattan distance between two points
    #[must_use]
    pub fn manhattan_distance(&self, other: Self) -> T {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    /// 4 Neighbors of a point
    #[must_use]
    pub fn neighbors4(&self) -> [Self; 4] {
        let one = T::one();

        [
            Self::new(self.x, self.y - one),
            Self::new(self.x + one, self.y),
            Self::new(self.x, self.y + one),
            Self::new(self.x - one, self.y),
        ]
    }

    /// 8 Neighbors of a point
    #[must_use]
    pub fn neighbors8(&self) -> [Self; 8] {
        let one = T::one();
        let neighbors4 = self.neighbors4();

        [
            neighbors4[0],
            Self::new(self.x + one, self.y - one),
            neighbors4[1],
            Self::new(self.x + one, self.y + one),
            neighbors4[2],
            Self::new(self.x - one, self.y + one),
            neighbors4[3],
            Self::new(self.x - one, self.y - one),
        ]
    }
}

impl<T: Copy + Neg<Output = T>> Point<T> {
    #[must_use]
    pub fn rotate_90(&self) -> Self {
        Self::new(-self.y, self.x)
    }

    #[must_use]
    pub fn rotate_180(&self) -> Self {
        Self::new(-self.x, -self.y)
    }

    #[must_use]
    pub fn rotate_270(&self) -> Self {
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

impl<T: Midpoint> Point<T> {
    #[must_use]
    pub fn midpoint(self, other: Self) -> Self {
        Self::new(self.x.midpoint(other.x), self.y.midpoint(other.y))
    }
}
impl<T: Add<Output = T>> Add<Vector2<T>> for Point<T> {
    type Output = Self;

    fn add(self, rhs: Vector2<T>) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<T: Sub<Output = T>> Sub<Vector2<T>> for Point<T> {
    type Output = Self;

    fn sub(self, rhs: Vector2<T>) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl<T: Sub<Output = T>> Sub for Point<T> {
    type Output = Vector2<T>;

    fn sub(self, rhs: Self) -> Self::Output {
        Vector2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl<T: AddAssign> AddAssign<Vector2<T>> for Point<T> {
    fn add_assign(&mut self, rhs: Vector2<T>) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl<T: SubAssign> SubAssign<Vector2<T>> for Point<T> {
    fn sub_assign(&mut self, rhs: Vector2<T>) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Point<usize> {
    #[must_use]
    pub fn checked_translate(self, delta: Vector2<isize>) -> Option<Self> {
        Some(Self::new(
            self.x.checked_add_signed(delta.x)?,
            self.y.checked_add_signed(delta.y)?,
        ))
    }
}
impl<T: FromStr> Coordinate<T> for Point<T> {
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

impl<T: FromStr> FromStr for Point<T> {
    type Err = ConversionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_str_sep(s, ",")
    }
}

impl<T> From<(T, T)> for Point<T> {
    fn from((x, y): (T, T)) -> Self {
        Self::new(x, y)
    }
}

impl<T: Display> Display for Point<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}

impl TryFrom<Point> for (usize, usize) {
    type Error = ConversionError;

    fn try_from(point: Point) -> Result<Self, Self::Error> {
        Ok((
            usize::try_from(point.x).map_err(|_| ConversionError::OutOfRange {
                value: point.x,
                target: "usize",
            })?,
            usize::try_from(point.y).map_err(|_| ConversionError::OutOfRange {
                value: point.y,
                target: "usize",
            })?,
        ))
    }
}

impl TryFrom<Point> for (i32, i32) {
    type Error = ConversionError;

    fn try_from(point: Point) -> Result<Self, Self::Error> {
        Ok((
            i32::try_from(point.x).map_err(|_| ConversionError::OutOfRange {
                value: point.x,
                target: "i32",
            })?,
            i32::try_from(point.y).map_err(|_| ConversionError::OutOfRange {
                value: point.y,
                target: "i32",
            })?,
        ))
    }
}

impl<T> Point<T> {
    pub fn try_cast<U>(self) -> Result<Point<U>, T::Error>
    where
        T: TryInto<U>,
    {
        Ok(Point::new(self.x.try_into()?, self.y.try_into()?))
    }
}

impl From<(usize, usize)> for Point<i64> {
    fn from((x, y): (usize, usize)) -> Self {
        Self::new(x as i64, y as i64)
    }
}

impl From<(i32, i32)> for Point<i64> {
    fn from((x, y): (i32, i32)) -> Self {
        Self::new(i64::from(x), i64::from(y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn should_create_point() {
        let point = Point::new(1, 2);
        assert_eq!(point.x, 1);
        assert_eq!(point.y, 2);
    }

    #[test]
    fn should_create_origin_point() {
        let point = Point::<i64>::origin();
        assert_eq!(point.x, 0);
        assert_eq!(point.y, 0);
    }

    #[test]
    fn should_calculate_manhattan_distance() {
        let point1 = Point::new(1, 2);
        let point2 = Point::new(3, 4);
        assert_eq!(point1.manhattan_distance(point2), 4);
    }
    #[test]
    fn should_calculate_manhattan_distance_from_origin() {
        let point1 = Point::origin();
        let point2 = Point::new(3, 4);
        assert_eq!(point1.manhattan_distance(point2), 7);
    }
    #[test]
    fn should_calculate_manhattan_distance_from_negative() {
        let point1 = Point::new(-3, -4);
        let point2 = Point::new(3, 4);
        assert_eq!(point1.manhattan_distance(point2), 14);
    }

    #[test]
    fn should_calculate_neighbors4_from_origin() {
        let point = Point::origin();
        let neighbors = point.neighbors4();
        let expected_neighbors = [
            Point::new(0, -1),
            Point::new(1, 0),
            Point::new(0, 1),
            Point::new(-1, 0),
        ];
        assert_eq!(neighbors, expected_neighbors);
    }

    #[test]
    fn should_calculate_neighbors8_from_origin() {
        let point = Point::origin();
        let neighbors = point.neighbors8();
        let expected_neighbors = [
            Point::new(0, -1),
            Point::new(1, -1),
            Point::new(1, 0),
            Point::new(1, 1),
            Point::new(0, 1),
            Point::new(-1, 1),
            Point::new(-1, 0),
            Point::new(-1, -1),
        ];
        assert_eq!(neighbors, expected_neighbors);
    }
    #[test]
    fn should_calculate_neighbors4_from_other_point() {
        let point = Point::new(5, 4);
        let neighbors = point.neighbors4();
        let expected_neighbors = [
            Point::new(5, 3),
            Point::new(6, 4),
            Point::new(5, 5),
            Point::new(4, 4),
        ];
        assert_eq!(neighbors, expected_neighbors);
    }

    #[test]
    fn should_calculate_neighbors8_from_other_point() {
        let point = Point::new(5, 4);
        let neighbors = point.neighbors8();
        let expected_neighbors = [
            Point::new(5, 3),
            Point::new(6, 3),
            Point::new(6, 4),
            Point::new(6, 5),
            Point::new(5, 5),
            Point::new(4, 5),
            Point::new(4, 4),
            Point::new(4, 3),
        ];
        assert_eq!(neighbors, expected_neighbors);
    }

    #[test]
    fn should_add_points() {
        let point = Point::new(1, 2);
        let vector = Vector2::new(3, 4);
        assert_eq!(point + vector, Point::new(4, 6));
    }

    #[test]
    fn should_subtract_points_to_vector2() {
        let point1 = Point::new(1, 2);
        let point2 = Point::new(3, 4);
        assert_eq!(point1 - point2, Vector2::new(-2, -2));
    }

    #[test]
    fn should_add_assign_points() {
        let mut point1 = Point::new(1, 2);
        point1 += Vector2::new(3, 4);
        assert_eq!(point1, Point::new(4, 6));
    }

    #[test]
    fn should_subtract_assign_points() {
        let mut point1 = Point::new(1, 2);
        point1 -= Vector2::new(3, 4);
        assert_eq!(point1, Point::new(-2, -2));
    }
    #[test]
    fn should_add_assign_points_from_origin() {
        let mut point1 = Point::origin();
        point1 += Vector2::new(3, 4);
        assert_eq!(point1, Point::new(3, 4));
    }

    #[test]
    fn should_subtract_assign_points_from_origin() {
        let mut point1 = Point::origin();
        point1 -= Vector2::new(3, 4);
        assert_eq!(point1, Point::new(-3, -4));
    }

    #[test]
    fn should_convert_i32_tuple_to_point() {
        let point: Point = (1, 2).into();
        assert_eq!(point.x, 1);
        assert_eq!(point.y, 2);
    }

    #[test]
    fn should_convert_i64_tuple_to_point() {
        let x: i64 = 1;
        let y: i64 = 2;
        let point: Point = (x, y).into();
        assert_eq!(point.x, 1);
        assert_eq!(point.y, 2);
    }

    #[test]
    fn should_convert_usize_tuple_to_point() {
        let x: usize = 1;
        let y: usize = 2;
        let point: Point = (x, y).into();
        assert_eq!(point.x, 1);
        assert_eq!(point.y, 2);
    }

    #[test]
    fn should_convert_i32_point_to_tuple() {
        let point = Point::new(1, 2);
        let res: Result<(i32, i32), _> = point.try_into();
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), (1, 2));
    }
    #[test]
    fn should_throw_error_when_convert_i32_point_to_tuple() {
        let point = Point::new(i32::MAX as i64 + 1, 2);
        let res: Result<(i32, i32), _> = point.try_into();
        assert!(res.is_err());
        assert_eq!(
            res.unwrap_err().to_string(),
            "cannot convert `2147483648` to `i32`"
        );
    }

    #[test]
    fn should_convert_usize_point_to_tuple() {
        let point = Point::new(1, 2);
        let res: Result<(usize, usize), _> = point.try_into();
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), (1, 2));
    }
    #[test]
    fn should_throw_error_when_convert_usize_point_to_tuple() {
        let point = Point::new(-1, 2);
        let res: Result<(usize, usize), _> = point.try_into();
        assert!(res.is_err());
        assert_eq!(
            res.unwrap_err().to_string(),
            "cannot convert `-1` to `usize`"
        );
    }

    #[test]
    fn should_create_unsigned_point() {
        let point = Point::<usize>::new(2, 3);

        assert_eq!(point.x, 2usize);
        assert_eq!(point.y, 3usize);
    }

    #[test]
    fn should_translate_unsigned_point() {
        let point = Point::<usize>::new(5, 5);
        let delta = Vector2::<isize>::new(-3, 2);

        assert_eq!(point.checked_translate(delta), Some(Point::new(2, 7)),);
    }

    #[test]
    fn should_reject_unsigned_translation_underflow() {
        let point = Point::<usize>::origin();
        let delta = Vector2::<isize>::new(-1, 0);

        assert_eq!(point.checked_translate(delta), None);
    }

    #[test]
    fn should_reject_unsigned_translation_overflow() {
        let point = Point::<usize>::new(usize::MAX, 0);

        assert_eq!(point.checked_translate(Vector2::new(1, 0)), None,);
    }

    #[test]
    fn should_parse_float_point() {
        let point: Point<f64> = "1.5,2.5".parse().unwrap();

        assert_eq!(point, Point::new(1.5, 2.5));
    }

    #[test]
    fn should_reject_negative_unsigned_coordinate() {
        assert!("-1,2".parse::<Point<usize>>().is_err());
    }

    #[test]
    fn should_calculate_midpoint_without_overflow() {
        let a = Point::new(i64::MAX, i64::MAX);
        let b = Point::new(i64::MAX - 2, i64::MAX - 2);

        assert_eq!(a.midpoint(b), Point::new(i64::MAX - 1, i64::MAX - 1),);
    }
}
