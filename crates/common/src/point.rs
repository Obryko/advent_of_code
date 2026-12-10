use crate::ConversionError;
use crate::coordinates::{parse_coordinates, parse_coordinates_sep};
use crate::vector::Vector2;
use std::fmt::{Display, Formatter};
use std::ops::{Add, AddAssign, Sub, SubAssign};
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

impl Point<i64> {
    /// Origin point
    #[must_use]
    pub fn origin() -> Self {
        Self::new(0, 0)
    }

    /// Manhattan distance between two points
    #[must_use]
    pub fn manhattan_distance(&self, other: Self) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    /// 4 Neighbors of a point
    #[must_use]
    pub fn neighbors4(&self) -> [Self; 4] {
        [
            Self::new(self.x, self.y - 1),
            Self::new(self.x + 1, self.y),
            Self::new(self.x, self.y + 1),
            Self::new(self.x - 1, self.y),
        ]
    }

    /// 8 Neighbors of a point
    #[must_use]
    pub fn neighbors8(&self) -> [Self; 8] {
        let neighbors4 = self.neighbors4();

        [
            neighbors4[0],
            Self::new(self.x + 1, self.y - 1),
            neighbors4[1],
            Self::new(self.x + 1, self.y + 1),
            neighbors4[2],
            Self::new(self.x - 1, self.y + 1),
            neighbors4[3],
            Self::new(self.x - 1, self.y - 1),
        ]
    }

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

    #[must_use]
    pub fn midpoint(self, other: Self) -> Self {
        Point::new(
            i64::midpoint(self.x, other.x),
            i64::midpoint(self.y, other.y),
        )
    }

    pub fn from_str_sep(input: &str, sep: &str) -> Result<Self, ConversionError> {
        parse_coordinates_sep(input, sep).map(Self::from)
    }
}

impl Add<Vector2> for Point {
    type Output = Self;

    fn add(self, rhs: Vector2) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub<Vector2> for Point {
    type Output = Self;

    fn sub(self, rhs: Vector2) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Sub<Point> for Point {
    type Output = Vector2;

    fn sub(self, rhs: Point) -> Self::Output {
        Vector2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl AddAssign<Vector2> for Point {
    fn add_assign(&mut self, rhs: Vector2) {
        *self = *self + rhs;
    }
}

impl SubAssign<Vector2> for Point {
    fn sub_assign(&mut self, rhs: Vector2) {
        *self = *self - rhs;
    }
}

impl FromStr for Point {
    type Err = ConversionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_str_sep(s, ",")
    }
}

impl TryFrom<(&str, &str)> for Point {
    type Error = ConversionError;

    fn try_from((x, y): (&str, &str)) -> Result<Self, Self::Error> {
        parse_coordinates(x, y).map(Self::from)
    }
}

impl From<(usize, usize)> for Point {
    fn from((x, y): (usize, usize)) -> Self {
        Self::new(x as i64, y as i64)
    }
}
impl From<(i64, i64)> for Point {
    fn from((x, y): (i64, i64)) -> Self {
        Self::new(x, y)
    }
}
impl From<(f64, f64)> for Point {
    fn from((x, y): (f64, f64)) -> Self {
        Self::new(x.round() as i64, y.round() as i64)
    }
}
impl From<(i32, i32)> for Point {
    fn from((x, y): (i32, i32)) -> Self {
        Self::new(i64::from(x), i64::from(y))
    }
}

impl Display for Point {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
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
}
