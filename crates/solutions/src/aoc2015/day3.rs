use aoc_common::geometry::direction::Direction;
use aoc_common::geometry::point::Point;
use aoc_toolkit::core::Day;
use std::collections::HashSet;

#[derive(Default)]
pub struct Solver {
    moves: Vec<Direction>,
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        self.moves = data
            .chars()
            .map(|c| match c {
                '^' => Direction::North,
                '>' => Direction::East,
                'v' => Direction::South,
                '<' => Direction::West,
                _ => panic!("Invalid direction"),
            })
            .collect();
    }

    fn task1(&self) -> String {
        let mut houses = HashSet::<Point>::new();
        houses.insert(Point::origin());

        self.moves.iter().fold(Point::origin(), |prev, movement| {
            do_move(&mut houses, prev, *movement)
        });

        houses.len().to_string()
    }

    fn task2(&self) -> String {
        let mut houses = HashSet::<Point>::new();
        houses.insert(Point::origin());

        self.moves.as_chunks::<2>().0.iter().fold(
            [Point::origin(), Point::origin()],
            |[santa, robot], movements| {
                [
                    do_move(&mut houses, santa, movements[0]),
                    do_move(&mut houses, robot, movements[1]),
                ]
            },
        );

        houses.len().to_string()
    }
}

fn do_move(houses: &mut HashSet<Point>, p: Point, direction: Direction) -> Point {
    let next = p + direction.delta();
    houses.insert(next);
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task1_1() {
        let mut solver = Solver::default();
        solver.parse(">".to_string());
        assert_eq!(solver.task1(), "2");
    }

    #[test]
    fn task1_2() {
        let mut solver = Solver::default();
        solver.parse("^>v<".to_string());
        assert_eq!(solver.task1(), "4");
    }

    #[test]
    fn task1_3() {
        let mut solver = Solver::default();
        solver.parse("^v^v^v^v^v".to_string());
        assert_eq!(solver.task1(), "2");
    }

    #[test]
    fn task2_1() {
        let mut solver = Solver::default();
        solver.parse("^v".to_string());
        assert_eq!(solver.task2(), "3");
    }

    #[test]
    fn task2_2() {
        let mut solver = Solver::default();
        solver.parse("^>v<".to_string());
        assert_eq!(solver.task2(), "3");
    }

    #[test]
    fn task2_3() {
        let mut solver = Solver::default();
        solver.parse("^v^v^v^v^v".to_string());
        assert_eq!(solver.task2(), "11");
    }
}
