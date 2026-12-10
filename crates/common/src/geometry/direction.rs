use crate::geometry::vector::Vector2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Direction {
    North = 0b0001,
    East = 0b0010,
    South = 0b0100,
    West = 0b1000,
}

impl Direction {
    #[must_use]
    pub const fn all() -> [Direction; 4] {
        [
            Direction::North,
            Direction::East,
            Direction::South,
            Direction::West,
        ]
    }

    #[must_use]
    pub const fn delta(&self) -> Vector2 {
        match self {
            Direction::North => Vector2::new(0, -1),
            Direction::East => Vector2::new(1, 0),
            Direction::South => Vector2::new(0, 1),
            Direction::West => Vector2::new(-1, 0),
        }
    }

    #[must_use]
    pub const fn opposite(&self) -> Direction {
        match self {
            Direction::North => Direction::South,
            Direction::East => Direction::West,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
        }
    }

    #[must_use]
    pub const fn mask(self) -> u8 {
        self as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn should_create_direction_north() {
        let direction = Direction::North;
        assert_eq!(direction, Direction::North);
    }

    #[test]
    fn should_create_direction_east() {
        let direction = Direction::East;
        assert_eq!(direction, Direction::East);
    }
    #[test]
    fn should_create_direction_south() {
        let direction = Direction::South;
        assert_eq!(direction, Direction::South);
    }

    #[test]
    fn should_create_direction_west() {
        let direction = Direction::West;
        assert_eq!(direction, Direction::West);
    }
    #[test]
    fn should_get_delta_for_direction_north() {
        let direction = Direction::North;
        assert_eq!(direction.delta(), Vector2::new(0, -1));
    }

    #[test]
    fn should_get_delta_for_direction_east() {
        let direction = Direction::East;
        assert_eq!(direction.delta(), Vector2::new(1, 0));
    }

    #[test]
    fn should_get_delta_for_direction_south() {
        let direction = Direction::South;
        assert_eq!(direction.delta(), Vector2::new(0, 1));
    }

    #[test]
    fn should_get_delta_for_direction_west() {
        let direction = Direction::West;
        assert_eq!(direction.delta(), Vector2::new(-1, 0));
    }

    #[test]
    fn should_get_opposite_direction_to_north() {
        let direction = Direction::North;
        assert_eq!(direction.opposite(), Direction::South);
    }

    #[test]
    fn should_get_opposite_direction_to_east() {
        let direction = Direction::East;
        assert_eq!(direction.opposite(), Direction::West);
    }

    #[test]
    fn should_get_opposite_direction_to_south() {
        let direction = Direction::South;
        assert_eq!(direction.opposite(), Direction::North);
    }

    #[test]
    fn should_get_opposite_direction_to_west() {
        let direction = Direction::West;
        assert_eq!(direction.opposite(), Direction::East);
    }

    #[test]
    fn should_get_all_directions() {
        let directions = Direction::all();
        assert_eq!(
            directions,
            [
                Direction::North,
                Direction::East,
                Direction::South,
                Direction::West
            ]
        );
    }

    #[test]
    fn should_have_disjoint_direction_masks() {
        let directions = Direction::all();

        for a in directions {
            for b in directions {
                assert_eq!(a.mask() & b.mask() != 0, a == b);
            }
        }
    }

    #[test]
    fn should_have_exactly_one_bit_per_direction() {
        for direction in Direction::all() {
            assert_eq!(direction.mask().count_ones(), 1);
        }
    }
}
