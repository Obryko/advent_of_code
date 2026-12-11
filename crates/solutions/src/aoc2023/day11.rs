use aoc_common::geometry::grid::Grid;
use aoc_common::geometry::point::Point;
use aoc_toolkit::core::Day;
use std::fmt::{Debug, Display, Formatter};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Space {
    Empty,
    Galaxy(usize),
}

impl Display for Space {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Space::Empty => write!(f, "."),
            Space::Galaxy(i) => write!(f, "{i}"),
        }
    }
}

impl Space {
    fn new(char: char, galaxy_index: usize) -> Self {
        match char {
            '.' => Self::Empty,
            '#' => Self::Galaxy(galaxy_index),
            _ => panic!("Wrong type of space!"),
        }
    }
}

#[derive(Debug, Default)]
pub struct Solver {
    data: Grid<Space>,
}

impl Display for Solver {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.data)
    }
}

impl Solver {
    fn empty_rows(&self) -> Vec<usize> {
        (0..self.data.height())
            .filter(|&y| {
                (0..self.data.width())
                    .all(|x| self.data.get((x, y).try_into().unwrap()) == Some(&Space::Empty))
            })
            .collect()
    }
    fn empty_columns(&self) -> Vec<usize> {
        (0..self.data.width())
            .filter(|&x| {
                (0..self.data.height())
                    .all(|y| self.data.get((x, y).try_into().unwrap()) == Some(&Space::Empty))
            })
            .collect()
    }

    fn get_empty_rows_between(empty: &[usize], start: i64, end: i64) -> i64 {
        let min = start.min(end);
        let max = start.max(end);

        empty
            .iter()
            .filter(|&&value| {
                let value: i64 = value.try_into().unwrap();
                value > min && value < max
            })
            .count()
            .try_into()
            .unwrap()
    }

    fn distance_between(
        &self,
        start: Point,
        end: Point,
        expansion_factor: i64,
        empty_rows: &[usize],
        empty_columns: &[usize],
    ) -> i64 {
        let distance = start.manhattan_distance(end);

        let empty_rows_between = Self::get_empty_rows_between(empty_columns, start.x, end.x);
        let empty_columns_between = Self::get_empty_rows_between(empty_rows, start.y, end.y);

        distance + ((empty_columns_between + empty_rows_between) * (expansion_factor - 1))
    }

    fn solve(&self, expansion_factor: i64) -> i64 {
        let empty_rows: &[usize] = &self.empty_rows();
        let empty_columns: &[usize] = &self.empty_columns();
        let galaxies = self
            .data
            .positions()
            .filter(|&point| matches!(self.data.get(point), Some(Space::Galaxy(_))))
            .collect::<Vec<_>>();

        galaxies
            .iter()
            .enumerate()
            .flat_map(|(i, start)| {
                galaxies.iter().skip(i + 1).map(move |end| {
                    self.distance_between(*start, *end, expansion_factor, empty_rows, empty_columns)
                })
            })
            .sum()
    }
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        let mut galaxy_index = 1;
        self.data = data
            .lines()
            .map(|line| {
                line.chars()
                    .map(|char| {
                        let space = Space::new(char, galaxy_index);
                        if space == Space::Galaxy(galaxy_index) {
                            galaxy_index += 1;
                        }
                        space
                    })
                    .collect::<Vec<Space>>()
            })
            .collect::<Vec<Vec<Space>>>()
            .try_into()
            .unwrap();
    }

    fn task1(&self) -> String {
        self.solve(2).to_string()
    }

    fn task2(&self) -> String {
        self.solve(1_000_000).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "...#......\n.......#..\n#.........\n..........\n......#...\n.#........\n.........#\n..........\n.......#..\n#...#.....";

    #[test]
    fn task_1() {
        let mut day = Solver::default();
        day.parse(INPUT.to_string());
        assert_eq!(day.task1(), "374");
    }

    #[test]
    fn task_2_10() {
        let mut day = Solver::default();
        day.parse(INPUT.to_string());
        assert_eq!(day.solve(10), 1030);
    }
    #[test]
    fn task_2_100() {
        let mut day = Solver::default();
        day.parse(INPUT.to_string());
        assert_eq!(day.solve(100), 8410);
    }
}
