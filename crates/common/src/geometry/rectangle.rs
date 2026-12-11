use crate::geometry::point::Point;
use crate::geometry::vector::Vector2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rectangle {
    corner: Point,
    diagonal: Vector2,
}

impl Rectangle {
    #[must_use]
    pub fn new(corner: Point, diagonal: Vector2) -> Self {
        let opposite = corner + diagonal;

        Self {
            corner: Point::new(corner.x.min(opposite.x), corner.y.min(opposite.y)),
            diagonal: Vector2::new(diagonal.x.abs(), diagonal.y.abs()),
        }
    }

    pub fn bounding_points(points: impl IntoIterator<Item = Point>) -> Option<Self> {
        let mut points = points.into_iter();
        let first = points.next()?;

        let (min, max) = points.fold((first, first), |(min, max), p| {
            (
                Point::new(min.x.min(p.x), min.y.min(p.y)),
                Point::new(max.x.max(p.x), max.y.max(p.y)),
            )
        });

        Some(Self::from((min, max)))
    }

    #[must_use]
    pub fn diagonal(&self) -> Vector2 {
        self.diagonal
    }

    #[must_use]
    pub fn is_square(&self) -> bool {
        self.width() == self.height()
    }

    pub fn positions(&self) -> impl Iterator<Item = Point> {
        let min = self.min();
        let max = self.max();

        (min.y..=max.y).flat_map(move |y| (min.x..=max.x).map(move |x| Point::new(x, y)))
    }

    #[must_use]
    pub fn min(&self) -> Point {
        self.corner
    }

    #[must_use]
    pub fn max(&self) -> Point {
        self.corner + self.diagonal
    }
    #[must_use]
    pub fn width(&self) -> u64 {
        self.diagonal.x.unsigned_abs()
    }

    #[must_use]
    pub fn height(&self) -> u64 {
        self.diagonal.y.unsigned_abs()
    }

    pub fn border(&self) -> impl Iterator<Item = Point> {
        let min = self.min();
        let max = self.max();

        let horizontal = std::iter::once(min.y)
            .chain((min.y != max.y).then_some(max.y))
            .flat_map(move |y| (min.x..=max.x).map(move |x| Point::new(x, y)));

        let vertical = std::iter::once(min.x)
            .chain((min.x != max.x).then_some(max.x))
            .flat_map(move |x| (min.y..max.y).skip(1).map(move |y| Point::new(x, y)));

        horizontal.chain(vertical)
    }

    #[must_use]
    pub fn corners(&self) -> [Point; 4] {
        let min = self.min();
        let max = self.max();

        [min, Point::new(max.x, min.y), max, Point::new(min.x, max.y)]
    }

    #[must_use]
    pub fn area(&self) -> u64 {
        self.width() * self.height()
    }

    #[must_use]
    pub fn cell_count(&self) -> u64 {
        (self.width() + 1) * (self.height() + 1)
    }

    #[must_use]
    pub fn contains(&self, point: Point) -> bool {
        let min = self.min();
        let max = self.max();

        (min.x..=max.x).contains(&point.x) && (min.y..=max.y).contains(&point.y)
    }

    #[must_use]
    pub fn intersects(&self, other: &Self) -> bool {
        let a_min = self.min();
        let a_max = self.max();
        let b_min = other.min();
        let b_max = other.max();

        !(a_max.x < b_min.x || a_min.x > b_max.x || a_max.y < b_min.y || a_min.y > b_max.y)
    }

    #[must_use]
    pub fn intersection(&self, other: &Self) -> Option<Self> {
        let a_min = self.min();
        let a_max = self.max();
        let b_min = other.min();
        let b_max = other.max();

        let min = Point::new(a_min.x.max(b_min.x), a_min.y.max(b_min.y));

        let max = Point::new(a_max.x.min(b_max.x), a_max.y.min(b_max.y));

        if min.x > max.x || min.y > max.y {
            return None;
        }

        Some(Self::from((min, max)))
    }

    #[must_use]
    pub fn bounding_box(&self, other: &Self) -> Self {
        let a_min = self.min();
        let a_max = self.max();
        let b_min = other.min();
        let b_max = other.max();

        let min = Point::new(a_min.x.min(b_min.x), a_min.y.min(b_min.y));

        let max = Point::new(a_max.x.max(b_max.x), a_max.y.max(b_max.y));

        Self::from((min, max))
    }
}

impl From<(Point, Vector2)> for Rectangle {
    fn from((corner, diagonal): (Point, Vector2)) -> Self {
        Self::new(corner, diagonal)
    }
}

impl From<[Point; 2]> for Rectangle {
    fn from([p1, p2]: [Point; 2]) -> Self {
        Self::from((p1, p2))
    }
}

impl From<(Point, Point)> for Rectangle {
    fn from((p1, p2): (Point, Point)) -> Self {
        Self::new(p1, p2 - p1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RectangleError {
    InvalidCorners([Point; 4]),
}

impl TryFrom<[Point; 4]> for Rectangle {
    type Error = RectangleError;

    fn try_from(points: [Point; 4]) -> Result<Self, Self::Error> {
        let rectangle =
            Self::bounding_points(points).ok_or(RectangleError::InvalidCorners(points))?;

        if rectangle.width() == 0
            || rectangle.height() == 0
            || !rectangle.corners().iter().all(|p| points.contains(p))
        {
            return Err(RectangleError::InvalidCorners(points));
        }

        Ok(rectangle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn point(x: i64, y: i64) -> Point {
        Point::new(x, y)
    }

    fn rect(from: (i64, i64), to: (i64, i64)) -> Rectangle {
        Rectangle::from((point(from.0, from.1), point(to.0, to.1)))
    }

    // --------------------------------------------------
    // Construction and normalization
    // --------------------------------------------------

    #[test]
    fn new_with_positive_diagonal() {
        let rectangle = Rectangle::new(point(2, 3), Vector2::new(4, 5));

        assert_eq!(rectangle.min(), point(2, 3));
        assert_eq!(rectangle.max(), point(6, 8));
        assert_eq!(rectangle.diagonal(), Vector2::new(4, 5));
    }

    #[test]
    fn new_normalizes_all_diagonal_directions() {
        let expected = rect((2, 3), (6, 8));

        let cases = [
            (point(2, 3), Vector2::new(4, 5)),
            (point(6, 3), Vector2::new(-4, 5)),
            (point(2, 8), Vector2::new(4, -5)),
            (point(6, 8), Vector2::new(-4, -5)),
        ];

        for (corner, diagonal) in cases {
            assert_eq!(Rectangle::new(corner, diagonal), expected,);
        }
    }

    #[test]
    fn new_with_negative_coordinates() {
        let rectangle = Rectangle::new(point(-2, -3), Vector2::new(-4, -5));

        assert_eq!(rectangle.min(), point(-6, -8));
        assert_eq!(rectangle.max(), point(-2, -3));
        assert_eq!(rectangle.diagonal(), Vector2::new(4, 5));
    }

    #[test]
    fn new_crossing_origin() {
        let rectangle = rect((-3, -2), (4, 5));

        assert_eq!(rectangle.min(), point(-3, -2));
        assert_eq!(rectangle.max(), point(4, 5));
        assert_eq!(rectangle.diagonal(), Vector2::new(7, 7));
    }

    #[test]
    fn new_with_zero_diagonal() {
        let rectangle = Rectangle::new(point(3, 5), Vector2::new(0, 0));

        assert_eq!(rectangle.min(), point(3, 5));
        assert_eq!(rectangle.max(), point(3, 5));
    }

    #[test]
    fn new_with_horizontal_diagonal() {
        let rectangle = Rectangle::new(point(5, 3), Vector2::new(-4, 0));

        assert_eq!(rectangle.min(), point(1, 3));
        assert_eq!(rectangle.max(), point(5, 3));
    }

    #[test]
    fn new_with_vertical_diagonal() {
        let rectangle = Rectangle::new(point(3, 5), Vector2::new(0, -4));

        assert_eq!(rectangle.min(), point(3, 1));
        assert_eq!(rectangle.max(), point(3, 5));
    }

    // --------------------------------------------------
    // Conversions
    // --------------------------------------------------

    #[test]
    fn from_point_and_vector() {
        let rectangle = Rectangle::from((point(2, 3), Vector2::new(4, 5)));

        assert_eq!(rectangle, rect((2, 3), (6, 8)));
    }

    #[test]
    fn from_two_points() {
        let rectangle = Rectangle::from((point(6, 8), point(2, 3)));

        assert_eq!(rectangle, rect((2, 3), (6, 8)));
    }

    #[test]
    fn from_two_point_array() {
        let rectangle = Rectangle::from([point(6, 3), point(2, 8)]);

        assert_eq!(rectangle, rect((2, 3), (6, 8)));
    }

    #[test]
    fn from_same_point() {
        let p = point(3, 5);

        let rectangle = Rectangle::from((p, p));

        assert_eq!(rectangle.min(), p);
        assert_eq!(rectangle.max(), p);
        assert_eq!(rectangle.cell_count(), 1);
    }

    #[test]
    fn try_from_four_valid_corners() {
        let points = [point(2, 3), point(6, 3), point(6, 8), point(2, 8)];

        assert_eq!(Rectangle::try_from(points), Ok(rect((2, 3), (6, 8))),);
    }

    #[test]
    fn try_from_four_corners_accepts_all_permutations() {
        let expected = rect((2, 3), (6, 8));
        let corners = expected.corners();

        for a in 0..4 {
            for b in 0..4 {
                for c in 0..4 {
                    for d in 0..4 {
                        if a == b || a == c || a == d || b == c || b == d || c == d {
                            continue;
                        }

                        let points = [corners[a], corners[b], corners[c], corners[d]];

                        assert_eq!(Rectangle::try_from(points), Ok(expected),);
                    }
                }
            }
        }
    }

    #[test]
    fn try_from_rejects_duplicate_corners() {
        let points = [point(0, 0), point(4, 0), point(4, 3), point(4, 3)];

        assert_eq!(
            Rectangle::try_from(points),
            Err(RectangleError::InvalidCorners(points)),
        );
    }

    #[test]
    fn try_from_rejects_trapezoid() {
        let points = [point(0, 0), point(4, 0), point(3, 3), point(0, 3)];

        assert_eq!(
            Rectangle::try_from(points),
            Err(RectangleError::InvalidCorners(points)),
        );
    }

    #[test]
    fn try_from_rejects_rotated_rectangle() {
        let points = [point(0, 2), point(2, 0), point(4, 2), point(2, 4)];

        assert_eq!(
            Rectangle::try_from(points),
            Err(RectangleError::InvalidCorners(points)),
        );
    }

    #[test]
    fn try_from_rejects_collinear_points() {
        let cases = [
            [point(0, 0), point(1, 0), point(2, 0), point(3, 0)],
            [point(0, 0), point(0, 1), point(0, 2), point(0, 3)],
            [point(0, 0), point(1, 1), point(2, 2), point(3, 3)],
        ];

        for points in cases {
            assert_eq!(
                Rectangle::try_from(points),
                Err(RectangleError::InvalidCorners(points)),
            );
        }
    }

    #[test]
    fn try_from_rejects_interior_point() {
        let points = [point(0, 0), point(4, 0), point(4, 4), point(2, 2)];

        assert_eq!(
            Rectangle::try_from(points),
            Err(RectangleError::InvalidCorners(points)),
        );
    }

    // --------------------------------------------------
    // Dimensions and geometry
    // --------------------------------------------------

    #[test]
    fn width_and_height() {
        let rectangle = rect((2, 3), (6, 8));

        assert_eq!(rectangle.width(), 4);
        assert_eq!(rectangle.height(), 5);
    }

    #[test]
    fn dimensions_with_negative_coordinates() {
        let rectangle = rect((-5, -8), (-2, -3));

        assert_eq!(rectangle.width(), 3);
        assert_eq!(rectangle.height(), 5);
    }

    #[test]
    fn is_square_for_equal_dimensions() {
        assert!(rect((0, 0), (4, 4)).is_square());
        assert!(rect((-2, -2), (2, 2)).is_square());
    }

    #[test]
    fn is_square_for_unequal_dimensions() {
        assert!(!rect((0, 0), (4, 3)).is_square());
        assert!(!rect((0, 0), (0, 3)).is_square());
        assert!(!rect((0, 0), (3, 0)).is_square());
    }

    #[test]
    fn single_point_is_square() {
        assert!(rect((2, 3), (2, 3)).is_square());
    }

    #[test]
    fn area_and_cell_count() {
        let rectangle = rect((0, 0), (4, 3));

        assert_eq!(rectangle.area(), 12);
        assert_eq!(rectangle.cell_count(), 20);
    }

    #[test]
    fn area_and_cell_count_for_single_point() {
        let rectangle = rect((0, 0), (0, 0));

        assert_eq!(rectangle.area(), 0);
        assert_eq!(rectangle.cell_count(), 1);
    }

    #[test]
    fn area_and_cell_count_for_lines() {
        let cases = [rect((0, 0), (5, 0)), rect((0, 0), (0, 5))];

        for rectangle in cases {
            assert_eq!(rectangle.area(), 0);
            assert_eq!(rectangle.cell_count(), 6);
        }
    }

    #[test]
    fn corners_are_returned_in_order() {
        let rectangle = rect((2, 3), (6, 8));

        assert_eq!(
            rectangle.corners(),
            [point(2, 3), point(6, 3), point(6, 8), point(2, 8),],
        );
    }

    #[test]
    fn corners_for_single_point() {
        let p = point(2, 3);
        let rectangle = Rectangle::from((p, p));

        assert_eq!(rectangle.corners(), [p; 4]);
    }

    #[test]
    fn corners_for_horizontal_line() {
        let rectangle = rect((0, 0), (4, 0));

        assert_eq!(
            rectangle.corners(),
            [point(0, 0), point(4, 0), point(4, 0), point(0, 0),],
        );
    }

    #[test]
    fn corners_for_vertical_line() {
        let rectangle = rect((0, 0), (0, 4));

        assert_eq!(
            rectangle.corners(),
            [point(0, 0), point(0, 0), point(0, 4), point(0, 4),],
        );
    }

    // --------------------------------------------------
    // Positions iterator
    // --------------------------------------------------

    #[test]
    fn positions_are_returned_in_row_major_order() {
        let rectangle = rect((1, 2), (3, 3));

        assert_eq!(
            rectangle.positions().collect::<Vec<_>>(),
            vec![
                point(1, 2),
                point(2, 2),
                point(3, 2),
                point(1, 3),
                point(2, 3),
                point(3, 3),
            ],
        );
    }

    #[test]
    fn positions_for_single_point() {
        let rectangle = rect((2, 3), (2, 3));

        assert_eq!(rectangle.positions().collect::<Vec<_>>(), vec![point(2, 3)],);
    }

    #[test]
    fn positions_for_horizontal_line() {
        let rectangle = rect((1, 2), (4, 2));

        assert_eq!(
            rectangle.positions().collect::<Vec<_>>(),
            vec![point(1, 2), point(2, 2), point(3, 2), point(4, 2),],
        );
    }

    #[test]
    fn positions_for_vertical_line() {
        let rectangle = rect((1, 2), (1, 5));

        assert_eq!(
            rectangle.positions().collect::<Vec<_>>(),
            vec![point(1, 2), point(1, 3), point(1, 4), point(1, 5),],
        );
    }

    #[test]
    fn positions_with_negative_coordinates() {
        let rectangle = rect((-1, -1), (1, 1));

        assert_eq!(rectangle.positions().count(), 9);
        assert!(rectangle.positions().any(|p| p == point(0, 0)));
    }

    #[test]
    fn positions_do_not_contain_duplicates() {
        let rectangle = rect((-3, -3), (3, 3));

        let positions: HashSet<_> = rectangle.positions().collect();

        assert_eq!(Ok(positions.len()), usize::try_from(rectangle.cell_count()));
    }

    #[test]
    fn positions_iterator_can_be_partially_consumed() {
        let rectangle = rect((0, 0), (100, 100));

        assert_eq!(
            rectangle.positions().take(3).collect::<Vec<_>>(),
            vec![point(0, 0), point(1, 0), point(2, 0),],
        );
    }

    // --------------------------------------------------
    // Border iterator
    // --------------------------------------------------

    #[test]
    fn border_contains_expected_points() {
        let rectangle = rect((0, 0), (2, 2));

        let expected = HashSet::from([
            point(0, 0),
            point(1, 0),
            point(2, 0),
            point(0, 1),
            point(2, 1),
            point(0, 2),
            point(1, 2),
            point(2, 2),
        ]);

        assert_eq!(rectangle.border().collect::<HashSet<_>>(), expected,);
    }

    #[test]
    fn border_does_not_contain_interior_points() {
        let rectangle = rect((0, 0), (4, 4));

        assert!(!rectangle.border().any(|p| p == point(2, 2)));
    }

    #[test]
    fn border_does_not_contain_duplicates() {
        let rectangle = rect((0, 0), (5, 3));

        let positions: Vec<_> = rectangle.border().collect();
        let unique: HashSet<_> = positions.iter().copied().collect();

        assert_eq!(positions.len(), unique.len());
        assert_eq!(positions.len(), 16);
    }

    #[test]
    fn border_for_single_point() {
        let rectangle = rect((3, 5), (3, 5));

        assert_eq!(rectangle.border().collect::<Vec<_>>(), vec![point(3, 5)],);
    }

    #[test]
    fn border_for_horizontal_line() {
        let rectangle = rect((0, 0), (5, 0));

        assert_eq!(
            rectangle.border().collect::<Vec<_>>(),
            rectangle.positions().collect::<Vec<_>>(),
        );
    }

    #[test]
    fn border_for_vertical_line() {
        let rectangle = rect((0, 0), (0, 5));

        let border: HashSet<_> = rectangle.border().collect();
        let positions: HashSet<_> = rectangle.positions().collect();

        assert_eq!(border, positions);
        assert_eq!(rectangle.border().count(), 6);
    }

    #[test]
    fn border_for_rectangle_without_interior() {
        let rectangle = rect((0, 0), (1, 4));

        assert_eq!(
            rectangle.border().collect::<HashSet<_>>(),
            rectangle.positions().collect::<HashSet<_>>(),
        );

        assert_eq!(rectangle.border().count(), 10);
    }

    // --------------------------------------------------
    // Contains
    // --------------------------------------------------

    #[test]
    fn contains_interior_point() {
        let rectangle = rect((0, 0), (4, 4));

        assert!(rectangle.contains(point(2, 2)));
    }

    #[test]
    fn contains_all_corners() {
        let rectangle = rect((0, 0), (4, 4));

        for corner in rectangle.corners() {
            assert!(rectangle.contains(corner));
        }
    }

    #[test]
    fn contains_border_points() {
        let rectangle = rect((0, 0), (4, 4));

        for p in rectangle.border() {
            assert!(rectangle.contains(p));
        }
    }

    #[test]
    fn does_not_contain_exterior_points() {
        let rectangle = rect((0, 0), (4, 4));

        let outside = [
            point(-1, 2),
            point(5, 2),
            point(2, -1),
            point(2, 5),
            point(-1, -1),
            point(5, 5),
        ];

        for p in outside {
            assert!(!rectangle.contains(p));
        }
    }

    #[test]
    fn contains_with_negative_coordinates() {
        let rectangle = rect((-5, -5), (-1, -1));

        assert!(rectangle.contains(point(-3, -3)));
        assert!(!rectangle.contains(point(0, 0)));
    }

    #[test]
    fn single_point_contains_only_itself() {
        let rectangle = rect((2, 3), (2, 3));

        assert!(rectangle.contains(point(2, 3)));
        assert!(!rectangle.contains(point(2, 4)));
        assert!(!rectangle.contains(point(3, 3)));
    }

    // --------------------------------------------------
    // Intersects
    // --------------------------------------------------

    #[test]
    fn intersects_overlapping_rectangle() {
        let a = rect((0, 0), (4, 4));
        let b = rect((2, 2), (6, 6));

        assert!(a.intersects(&b));
        assert!(b.intersects(&a));
    }

    #[test]
    fn intersects_itself() {
        let rectangle = rect((0, 0), (4, 4));

        assert!(rectangle.intersects(&rectangle));
    }

    #[test]
    fn intersects_contained_rectangle() {
        let outer = rect((0, 0), (10, 10));
        let inner = rect((2, 2), (4, 4));

        assert!(outer.intersects(&inner));
        assert!(inner.intersects(&outer));
    }

    #[test]
    fn does_not_intersect_disjoint_rectangles() {
        let a = rect((0, 0), (4, 4));

        let disjoint = [
            rect((-5, 0), (-1, 4)),
            rect((5, 0), (9, 4)),
            rect((0, -5), (4, -1)),
            rect((0, 5), (4, 9)),
            rect((5, 5), (9, 9)),
        ];

        for b in disjoint {
            assert!(!a.intersects(&b));
            assert!(!b.intersects(&a));
        }
    }

    #[test]
    fn intersects_at_corner() {
        let a = rect((0, 0), (4, 4));
        let b = rect((4, 4), (8, 8));

        assert!(a.intersects(&b));
    }

    #[test]
    fn intersects_at_edge() {
        let a = rect((0, 0), (4, 4));
        let b = rect((4, 0), (8, 4));

        assert!(a.intersects(&b));
    }

    #[test]
    fn intersects_single_point() {
        let a = rect((0, 0), (4, 4));
        let b = rect((2, 2), (2, 2));

        assert!(a.intersects(&b));
        assert!(b.intersects(&a));
    }

    #[test]
    fn intersects_crossing_lines() {
        let horizontal = rect((0, 2), (4, 2));
        let vertical = rect((2, 0), (2, 4));

        assert!(horizontal.intersects(&vertical));
    }

    // --------------------------------------------------
    // Intersection
    // --------------------------------------------------

    #[test]
    fn intersection_of_overlapping_rectangles() {
        let a = rect((0, 0), (4, 4));
        let b = rect((2, 2), (6, 6));

        assert_eq!(a.intersection(&b), Some(rect((2, 2), (4, 4))),);
    }

    #[test]
    fn intersection_is_commutative() {
        let a = rect((0, 0), (4, 4));
        let b = rect((2, 2), (6, 6));

        assert_eq!(a.intersection(&b), b.intersection(&a));
    }

    #[test]
    fn intersection_with_itself() {
        let rectangle = rect((0, 0), (4, 4));

        assert_eq!(rectangle.intersection(&rectangle), Some(rectangle),);
    }

    #[test]
    fn intersection_of_contained_rectangle() {
        let outer = rect((0, 0), (10, 10));
        let inner = rect((2, 2), (4, 4));

        assert_eq!(outer.intersection(&inner), Some(inner));
        assert_eq!(inner.intersection(&outer), Some(inner));
    }

    #[test]
    fn intersection_of_disjoint_rectangles() {
        let a = rect((0, 0), (4, 4));
        let b = rect((5, 5), (9, 9));

        assert_eq!(a.intersection(&b), None);
    }

    #[test]
    fn intersection_of_rectangles_touching_at_corner() {
        let a = rect((0, 0), (4, 4));
        let b = rect((4, 4), (8, 8));

        assert_eq!(a.intersection(&b), Some(rect((4, 4), (4, 4))),);
    }

    #[test]
    fn intersection_of_rectangles_touching_at_vertical_edge() {
        let a = rect((0, 0), (4, 4));
        let b = rect((4, 0), (8, 4));

        assert_eq!(a.intersection(&b), Some(rect((4, 0), (4, 4))),);
    }

    #[test]
    fn intersection_of_rectangles_touching_at_horizontal_edge() {
        let a = rect((0, 0), (4, 4));
        let b = rect((0, 4), (4, 8));

        assert_eq!(a.intersection(&b), Some(rect((0, 4), (4, 4))),);
    }

    #[test]
    fn intersection_of_crossing_lines() {
        let horizontal = rect((0, 2), (4, 2));
        let vertical = rect((2, 0), (2, 4));

        assert_eq!(
            horizontal.intersection(&vertical),
            Some(rect((2, 2), (2, 2))),
        );
    }

    #[test]
    fn intersection_with_negative_coordinates() {
        let a = rect((-5, -5), (0, 0));
        let b = rect((-3, -3), (3, 3));

        assert_eq!(a.intersection(&b), Some(rect((-3, -3), (0, 0))),);
    }

    // --------------------------------------------------
    // Bounding box
    // --------------------------------------------------

    #[test]
    fn bounding_box_of_overlapping_rectangles() {
        let a = rect((0, 0), (4, 4));
        let b = rect((2, 2), (6, 6));

        assert_eq!(a.bounding_box(&b), rect((0, 0), (6, 6)),);
    }

    #[test]
    fn bounding_box_of_disjoint_rectangles() {
        let a = rect((0, 0), (2, 2));
        let b = rect((5, 5), (7, 7));

        assert_eq!(a.bounding_box(&b), rect((0, 0), (7, 7)),);
    }

    #[test]
    fn bounding_box_of_contained_rectangle() {
        let outer = rect((0, 0), (10, 10));
        let inner = rect((2, 2), (4, 4));

        assert_eq!(outer.bounding_box(&inner), outer);
    }

    #[test]
    fn bounding_box_with_itself() {
        let rectangle = rect((0, 0), (4, 4));

        assert_eq!(rectangle.bounding_box(&rectangle), rectangle,);
    }

    #[test]
    fn bounding_box_is_commutative() {
        let a = rect((-3, 0), (4, 7));
        let b = rect((2, -5), (10, 3));

        assert_eq!(a.bounding_box(&b), b.bounding_box(&a));
    }

    #[test]
    fn bounding_box_of_two_single_points() {
        let a = rect((-2, 3), (-2, 3));
        let b = rect((4, -5), (4, -5));

        assert_eq!(a.bounding_box(&b), rect((-2, -5), (4, 3)),);
    }

    // --------------------------------------------------
    // Bounding points
    // --------------------------------------------------

    #[test]
    fn bounding_points_of_empty_iterator() {
        assert_eq!(
            Rectangle::bounding_points(std::iter::empty::<Point>()),
            None,
        );
    }

    #[test]
    fn bounding_points_of_single_point() {
        assert_eq!(
            Rectangle::bounding_points([point(2, 3)]),
            Some(rect((2, 3), (2, 3))),
        );
    }

    #[test]
    fn bounding_points_of_multiple_points() {
        let points = [
            point(2, 3),
            point(6, 1),
            point(4, 8),
            point(-2, 5),
            point(0, 0),
        ];

        assert_eq!(
            Rectangle::bounding_points(points),
            Some(rect((-2, 0), (6, 8))),
        );
    }

    #[test]
    fn bounding_points_accepts_duplicates() {
        let points = [point(2, 3), point(2, 3), point(4, 5), point(4, 5)];

        assert_eq!(
            Rectangle::bounding_points(points),
            Some(rect((2, 3), (4, 5))),
        );
    }

    #[test]
    fn bounding_points_accepts_collinear_points() {
        let points = [point(0, 2), point(2, 2), point(4, 2)];

        assert_eq!(
            Rectangle::bounding_points(points),
            Some(rect((0, 2), (4, 2))),
        );
    }

    #[test]
    fn bounding_points_is_independent_of_order() {
        let points = [point(0, 3), point(5, 0), point(-2, 1)];

        assert_eq!(
            Rectangle::bounding_points(points),
            Rectangle::bounding_points(points.into_iter().rev()),
        );
    }

    #[test]
    fn bounding_points_contains_every_input_point() {
        let points = [point(-4, -2), point(3, 7), point(2, 3), point(-1, 5)];

        let rectangle = Rectangle::bounding_points(points).unwrap();

        assert!(points.into_iter().all(|p| rectangle.contains(p)));
    }

    // --------------------------------------------------
    // Equality and hashing
    // --------------------------------------------------

    #[test]
    fn equivalent_rectangles_are_equal() {
        let a = rect((0, 0), (4, 3));
        let b = rect((4, 3), (0, 0));
        let c = rect((0, 3), (4, 0));
        let d = rect((4, 0), (0, 3));

        assert_eq!(a, b);
        assert_eq!(a, c);
        assert_eq!(a, d);
    }

    #[test]
    fn different_rectangles_are_not_equal() {
        assert_ne!(rect((0, 0), (4, 3)), rect((1, 1), (5, 4)),);
    }

    #[test]
    fn equivalent_rectangles_are_deduplicated_in_hash_set() {
        let rectangles = HashSet::from([
            rect((0, 0), (4, 3)),
            rect((4, 3), (0, 0)),
            rect((0, 3), (4, 0)),
            rect((4, 0), (0, 3)),
        ]);

        assert_eq!(rectangles.len(), 1);
    }

    // --------------------------------------------------
    // Mathematical properties
    // --------------------------------------------------

    #[test]
    fn normalization_invariants() {
        for x1 in -3..=3 {
            for y1 in -3..=3 {
                for x2 in -3..=3 {
                    for y2 in -3..=3 {
                        let rectangle = rect((x1, y1), (x2, y2));

                        assert!(rectangle.diagonal().x >= 0);
                        assert!(rectangle.diagonal().y >= 0);

                        assert!(rectangle.min().x <= rectangle.max().x);
                        assert!(rectangle.min().y <= rectangle.max().y);

                        assert!(rectangle.contains(point(x1, y1)));
                        assert!(rectangle.contains(point(x2, y2)));

                        assert_eq!(rectangle, rect((x2, y2), (x1, y1)),);
                    }
                }
            }
        }
    }

    #[test]
    fn positions_match_cell_count_for_all_dimensions() {
        for width in 0..=10 {
            for height in 0..=10 {
                let rectangle = rect((0, 0), (width, height));

                assert_eq!(
                    Ok(rectangle.positions().count()),
                    usize::try_from(rectangle.cell_count()),
                );
            }
        }
    }

    #[test]
    fn every_position_is_contained_in_rectangle() {
        for width in 0..=10 {
            for height in 0..=10 {
                let rectangle = rect((-3, -3), (width, height));

                assert!(rectangle.positions().all(|p| rectangle.contains(p)));
            }
        }
    }

    #[test]
    fn border_matches_mathematical_perimeter() {
        for width in 0..=10 {
            for height in 0..=10 {
                let rectangle = rect((0, 0), (width, height));

                let w = rectangle.width();
                let h = rectangle.height();

                let expected = if w == 0 || h == 0 {
                    rectangle.cell_count()
                } else {
                    2 * (w + h)
                };

                assert_eq!(
                    Ok(rectangle.border().count()),
                    usize::try_from(expected),
                    "Invalid border for {width} x {height}",
                );

                assert_eq!(
                    Ok(rectangle.border().collect::<HashSet<_>>().len()),
                    usize::try_from(expected),
                );
            }
        }
    }

    #[test]
    fn border_matches_filtered_positions() {
        for width in 0..=10 {
            for height in 0..=10 {
                let rectangle = rect((-2, -2), (width - 2, height - 2));

                let min = rectangle.min();
                let max = rectangle.max();

                let expected: HashSet<_> = rectangle
                    .positions()
                    .filter(|p| p.x == min.x || p.x == max.x || p.y == min.y || p.y == max.y)
                    .collect();

                assert_eq!(rectangle.border().collect::<HashSet<_>>(), expected,);
            }
        }
    }

    #[test]
    fn intersection_matches_intersection_of_position_sets() {
        let a = rect((-2, -2), (2, 2));
        let a_positions: HashSet<_> = a.positions().collect();

        for x in -5..=5 {
            for y in -5..=5 {
                for width in 0..=3 {
                    for height in 0..=3 {
                        let b = rect((x, y), (x + width, y + height));

                        let b_positions: HashSet<_> = b.positions().collect();

                        let expected: HashSet<_> =
                            a_positions.intersection(&b_positions).copied().collect();

                        let actual: HashSet<_> = a
                            .intersection(&b)
                            .into_iter()
                            .flat_map(|rectangle| rectangle.positions().collect::<Vec<_>>())
                            .collect();

                        assert_eq!(actual, expected);
                        assert_eq!(a.intersects(&b), !expected.is_empty());
                        assert_eq!(a.intersection(&b), b.intersection(&a));
                    }
                }
            }
        }
    }

    #[test]
    fn bounding_box_contains_both_rectangles() {
        let a = rect((-2, -2), (2, 2));

        for x in -5..=5 {
            for y in -5..=5 {
                let b = rect((x, y), (x + 3, y + 3));

                let bounding = a.bounding_box(&b);

                assert!(
                    a.positions()
                        .chain(b.positions())
                        .all(|p| bounding.contains(p))
                );

                assert_eq!(a.bounding_box(&b), b.bounding_box(&a),);
            }
        }
    }

    #[test]
    fn union_cell_count_satisfies_inclusion_exclusion() {
        let a = rect((-2, -2), (2, 2));

        for x in -5..=5 {
            for y in -5..=5 {
                let b = rect((x, y), (x + 3, y + 3));

                let union: HashSet<_> = a.positions().chain(b.positions()).collect();

                let intersection_count = a
                    .intersection(&b)
                    .map_or(0, |rectangle| rectangle.cell_count());

                assert_eq!(
                    union.len(),
                    usize::try_from(a.cell_count() + b.cell_count() - intersection_count).unwrap(),
                );
            }
        }
    }
}
