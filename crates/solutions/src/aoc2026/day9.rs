use aoc_common::csp::constraint::{ConstraintStatus, Contradiction};
use aoc_common::geometry::direction::Direction;
use aoc_common::geometry::grid::Grid;
use aoc_common::geometry::point::Point;
use aoc_toolkit::core::Day;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Trace {
    Vertical = Direction::North.mask() | Direction::South.mask(),
    Horizontal = Direction::East.mask() | Direction::West.mask(),
    SouthEast = Direction::South.mask() | Direction::East.mask(),
    SouthWest = Direction::South.mask() | Direction::West.mask(),
    NorthEast = Direction::North.mask() | Direction::East.mask(),
    NorthWest = Direction::North.mask() | Direction::West.mask(),
}

impl Trace {
    const fn all() -> [Self; 6] {
        [
            Self::Vertical,
            Self::Horizontal,
            Self::SouthEast,
            Self::SouthWest,
            Self::NorthEast,
            Self::NorthWest,
        ]
    }
    const fn mask(self) -> u8 {
        self as u8
    }
    const fn connects(self, direction: Direction) -> bool {
        self.mask() & direction.mask() != 0
    }
    const fn cost(self) -> usize {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::SouthEast => 5,
            Self::SouthWest => 7,
            Self::NorthEast => 11,
            Self::NorthWest => 13,
        }
    }

    const fn char(self) -> char {
        match self {
            Self::Vertical => '|',
            Self::Horizontal => '-',
            Self::SouthEast => 'F',
            Self::SouthWest => '7',
            Self::NorthEast => 'L',
            Self::NorthWest => 'J',
        }
    }

    const fn candidate_mask(self) -> u8 {
        let value: u8 = match self {
            Self::Vertical => 0,
            Self::Horizontal => 1,
            Self::SouthEast => 2,
            Self::SouthWest => 3,
            Self::NorthEast => 4,
            Self::NorthWest => 5,
        };
        1 << value
    }
}

impl TryFrom<char> for Trace {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '|' => Ok(Self::Vertical),
            '-' => Ok(Self::Horizontal),
            'F' => Ok(Self::SouthEast),
            '7' => Ok(Self::SouthWest),
            'L' => Ok(Self::NorthEast),
            'J' => Ok(Self::NorthWest),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceCandidates(u8);

impl TraceCandidates {
    const fn all() -> Self {
        Self(0b0011_1111)
    }
    const fn contains(self, trace: Trace) -> bool {
        self.0 & trace.candidate_mask() != 0
    }
    fn remove(&mut self, trace: Trace) -> bool {
        let previous = self.0;

        self.0 &= !trace.candidate_mask();

        previous != self.0
    }
    const fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    const fn is_empty(self) -> bool {
        self.0 == 0
    }
    fn iter(self) -> impl Iterator<Item = Trace> {
        Trace::all()
            .into_iter()
            .filter(move |&trace| self.contains(trace))
    }
    fn resolved(self) -> Option<Trace> {
        if self.len() != 1 {
            return None;
        }
        self.iter().next()
    }
    fn required(self) -> u8 {
        self.iter()
            .map(Trace::mask)
            .reduce(|a, b| a & b)
            .expect("Empty candidate set")
    }

    fn allowed(self) -> u8 {
        self.iter().map(Trace::mask).fold(0, |a, b| a | b)
    }

    fn cost(self) -> usize {
        self.resolved().map_or(0usize, Trace::cost)
    }
}

impl From<Trace> for TraceCandidates {
    fn from(trace: Trace) -> Self {
        Self(trace.candidate_mask())
    }
}

impl TryFrom<char> for TraceCandidates {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::all()),
            c => Ok(Trace::try_from(c)?.into()),
        }
    }
}

use aoc_common::csp::domain::Domain;
use aoc_common::csp::propagation::propagate;
use aoc_common::csp::solver::{CspProblem, solve_with_worklist};
use aoc_common::csp::worklist::{GridWorklist, Worklist};
use aoc_common::search::bfs::bfs;

impl Domain for TraceCandidates {
    type Value = Trace;

    fn len(&self) -> usize {
        TraceCandidates::len(*self)
    }

    fn contains(&self, value: Trace) -> bool {
        TraceCandidates::contains(*self, value)
    }

    fn remove(&mut self, value: Trace) -> bool {
        TraceCandidates::remove(self, value)
    }

    fn iter(&self) -> impl Iterator<Item = Trace> {
        TraceCandidates::iter(*self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Obstruction,
    Trace(TraceCandidates),
}

impl TryFrom<char> for Tile {
    type Error = ();
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstruction),
            c => {
                let trace = TraceCandidates::try_from(c)?;
                Ok(Self::Trace(trace))
            }
        }
    }
}

impl Tile {
    fn cost(self, point: Point) -> usize {
        let cost = match self {
            Self::Obstruction => 0,
            Self::Trace(trace_candidate) => trace_candidate.cost(),
        };
        (1 + point.y + point.x * 1000) as usize * cost
    }

    fn is_unresolved(&self) -> bool {
        match self {
            Self::Obstruction => false,
            Self::Trace(candidates) => candidates.len() > 1,
        }
    }
}

#[derive(Default)]
pub struct Solver {
    pcb: Grid<Tile>,
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        self.pcb = data
            .lines()
            .map(|line| {
                line.chars()
                    .map(move |c| Tile::try_from(c).unwrap())
                    .collect()
            })
            .collect::<Vec<Vec<Tile>>>()
            .try_into()
            .unwrap();
    }

    fn task1(&self) -> String {
        let mut pcb = self.pcb.clone();

        Self::propagate(&mut pcb).expect("Contradiction during propagation");

        Self::count_microseconds(&pcb).to_string()
    }

    fn task2(&self) -> String {
        let solution =
            solve_with_worklist(self, self.pcb.clone(), &[&Self::single_circuit], |grid| {
                GridWorklist::new(grid.width(), grid.height())
            })
            .expect("No valid circuit found");

        Self::count_microseconds(&solution).to_string()
    }
}

impl Solver {
    fn single_circuit(grid: &Grid<Tile>) -> ConstraintStatus {
        let points: Vec<Point> = grid
            .indexed_iter()
            .filter_map(|(point, tile)| matches!(tile, Tile::Trace(_)).then_some(point))
            .collect();

        let total = points.len();
        let mut visited: HashSet<Point> = HashSet::new();

        for point in points {
            if visited.contains(&point) {
                continue;
            }

            let component = bfs(&point, |point| Self::forced_neighbors(grid, *point));
            let closed = component
                .keys()
                .all(|&point| Self::forced_neighbors(grid, point).count() == 2);
            if closed {
                return if component.len() == total {
                    ConstraintStatus::Satisfied
                } else {
                    ConstraintStatus::Violated
                };
            }
            visited.extend(component.into_keys());
        }
        ConstraintStatus::Undetermined
    }

    fn forced_neighbors(grid: &Grid<Tile>, point: Point) -> impl Iterator<Item = Point> + '_ {
        Direction::all().into_iter().filter_map(move |direction| {
            let Tile::Trace(candidates) = grid.get(point)? else {
                return None;
            };

            if candidates.required() & direction.mask() == 0 {
                return None;
            }

            let neighbor = point + direction.delta();

            let Tile::Trace(other) = grid.get(neighbor)? else {
                return None;
            };

            if other.required() & direction.opposite().mask() == 0 {
                return None;
            }

            Some(neighbor)
        })
    }

    fn count_microseconds(grid: &Grid<Tile>) -> usize {
        grid.indexed_iter()
            .map(|(point, tile)| tile.cost(point))
            .sum::<usize>()
    }

    fn constraints_at(grid: &Grid<Tile>, point: Point) -> (u8, u8) {
        Direction::all()
            .into_iter()
            .map(|direction| {
                let neighbor = grid.get(point + direction.delta());
                match neighbor {
                    None | Some(Tile::Obstruction) => (0, direction.mask()),
                    Some(Tile::Trace(candidates)) => {
                        let mask = direction.mask();
                        let opposite = direction.opposite().mask();
                        let required = candidates.required();
                        let allowed = candidates.allowed();
                        if required & opposite != 0 {
                            return (mask, 0);
                        }
                        if allowed & opposite == 0 {
                            return (0, mask);
                        }
                        (0, 0)
                    }
                }
            })
            .fold((0u8, 0u8), |acc, current| {
                (acc.0 | current.0, acc.1 | current.1)
            })
    }

    fn propagate_at(grid: &mut Grid<Tile>, point: Point) -> Result<bool, Contradiction> {
        let (required, forbidden) = Self::constraints_at(grid, point);

        let Some(Tile::Trace(candidates)) = grid.get_mut(point) else {
            return Ok(false);
        };

        let previous = *candidates;

        for trace in previous.iter() {
            let mask = trace.mask();

            if mask & required != required || mask & forbidden != 0 {
                candidates.remove(trace);
            }
        }

        if candidates.is_empty() {
            return Err(Contradiction);
        }

        Ok(previous != *candidates)
    }

    fn propagate(grid: &mut Grid<Tile>) -> Result<(), Contradiction> {
        let mut worklist = GridWorklist::new(grid.width(), grid.height());

        worklist.extend(
            grid.indexed_iter()
                .filter_map(|(point, tile)| matches!(tile, Tile::Trace(_)).then_some(point)),
        );

        propagate(
            grid,
            worklist,
            |grid, &point| Self::propagate_at(grid, point),
            |grid, &point| {
                point
                    .neighbors4()
                    .map(|neighbor| {
                        matches!(grid.get(neighbor), Some(Tile::Trace(_))).then_some(neighbor)
                    })
                    .into_iter()
                    .flatten()
            },
        )
    }
}

impl CspProblem for Solver {
    type State = Grid<Tile>;
    type Variable = Point;
    type Domain = TraceCandidates;

    type Dependencies = std::iter::Flatten<std::array::IntoIter<Option<Point>, 4>>;

    fn variables(&self, state: &Self::State) -> impl Iterator<Item = Point> {
        state
            .indexed_iter()
            .filter_map(|(point, tile)| matches!(tile, Tile::Trace(_)).then_some(point))
    }

    fn domain<'a>(&self, state: &'a Self::State, variable: &Point) -> &'a TraceCandidates {
        match &state[*variable] {
            Tile::Trace(candidates) => candidates,
            Tile::Obstruction => unreachable!(),
        }
    }

    fn assign(&self, state: &mut Self::State, variable: &Point, value: Trace) {
        state[*variable] = Tile::Trace(value.into());
    }

    fn revise(&self, state: &mut Self::State, variable: &Point) -> Result<bool, Contradiction> {
        Self::propagate_at(state, *variable)
    }

    fn dependencies(&self, state: &Self::State, variable: &Point) -> Self::Dependencies {
        variable
            .neighbors4()
            .map(|neighbor| matches!(state.get(neighbor), Some(Tile::Trace(_))).then_some(neighbor))
            .into_iter()
            .flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the public puzzle example here. Add a separate input if needed.
    const INPUT_1: &str = "...#..\n......\nF...F.\nL..7..\n......\n...#..";
    const INPUT_2: &str = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........";

    #[test]
    fn task1_0() {
        let input = "F-7\n|#|\nL-J";
        let mut solver = Solver::default();
        solver.parse(input.to_owned());
        assert_eq!(solver.task1(), "50104");
    }
    #[test]
    fn task1_1() {
        let mut solver = Solver::default();
        solver.parse(INPUT_1.to_owned());
        assert_eq!(solver.task1(), "290521");
    }
    #[test]
    fn task1_2() {
        let mut solver = Solver::default();
        solver.parse(INPUT_2.to_owned());
        assert_eq!(solver.task1(), "1853455");
    }

    #[test]
    fn task2_1() {
        let mut solver = Solver::default();
        solver.parse(INPUT_1.to_owned());
        assert_eq!(solver.task2(), "662985");
    }
    #[test]
    fn task2_2() {
        let mut solver = Solver::default();
        solver.parse(INPUT_2.to_owned());
        assert_eq!(solver.task2(), "2663193");
    }
}
