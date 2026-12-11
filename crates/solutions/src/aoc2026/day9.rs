use aoc_common::csp::constraint::{ConstraintStatus, Contradiction};
use aoc_common::csp::domain::Domain;
use aoc_common::csp::solver::{CspProblem, propagate_problem, solve_with_stats};
use aoc_common::csp::worklist::GridWorklist;
use aoc_common::geometry::direction::Direction;
use aoc_common::geometry::grid::Grid;
use aoc_common::geometry::point::Point;
use aoc_toolkit::core::Day;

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

const CONNECTION_MASKS: [(u8, u8); 64] = build_connection_masks();

const fn build_connection_masks() -> [(u8, u8); 64] {
    let mut result = [(0, 0); 64];
    let traces = Trace::all();

    let mut domain = 1;

    while domain < 64 {
        let mut required = 0b1111;
        let mut allowed = 0;

        let mut index = 0;

        while index < traces.len() {
            let trace = traces[index];

            if domain as u8 & trace.candidate_mask() != 0 {
                required &= trace.mask();
                allowed |= trace.mask();
            }

            index += 1;
        }

        result[domain] = (required, allowed);

        domain += 1;
    }

    result
}
const COMPATIBLE_CANDIDATES: [[u8; 16]; 16] = build_compatible_candidates();

const fn build_compatible_candidates() -> [[u8; 16]; 16] {
    let mut result = [[0u8; 16]; 16];
    let traces = Trace::all();

    let mut required = 0;

    while required < 16 {
        let mut forbidden = 0;

        while forbidden < 16 {
            let mut index = 0;

            while index < traces.len() {
                let trace = traces[index];
                let mask = trace.mask();

                if mask & required as u8 == required as u8 && mask & forbidden as u8 == 0 {
                    result[required][forbidden] |= trace.candidate_mask();
                }

                index += 1;
            }

            forbidden += 1;
        }

        required += 1;
    }

    result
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
    const fn resolved(self) -> Option<Trace> {
        if self.len() != 1 {
            return None;
        }

        Some(Trace::all()[self.0.trailing_zeros() as usize])
    }

    fn cost(self) -> usize {
        self.resolved().map_or(0usize, Trace::cost)
    }

    const fn connection_masks(self) -> (u8, u8) {
        assert!(!self.is_empty());

        CONNECTION_MASKS[self.0 as usize]
    }

    const fn required(self) -> u8 {
        self.connection_masks().0
    }

    const fn allowed(self) -> u8 {
        CONNECTION_MASKS[self.0 as usize].1
    }

    fn restrict(&mut self, required: u8, forbidden: u8) -> bool {
        let previous = self.0;

        self.0 &= COMPATIBLE_CANDIDATES[required as usize][forbidden as usize];

        previous != self.0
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
        usize::try_from(1 + point.y + point.x * 1000).unwrap() * cost
    }

    fn is_unresolved(self) -> bool {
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

        let worklist = GridWorklist::new(pcb.width(), pcb.height());

        propagate_problem(self, &mut pcb, worklist).expect("Contradiction during propagation");

        Self::count_microseconds(&pcb).to_string()
    }

    fn task2(&self) -> String {
        let (solution, stats) = solve_with_stats(
            self,
            self.pcb.clone(),
            &[&Self::single_circuit, &Self::possible_connectivity],
            |grid| GridWorklist::new(grid.width(), grid.height()),
        );

        eprintln!("{stats:#?}");

        let solution = solution.expect("No valid circuit found");

        Self::count_microseconds(&solution).to_string()
    }
}

impl Solver {
    fn possible_connectivity(grid: &Grid<Tile>) -> ConstraintStatus {
        let total = grid
            .iter()
            .filter(|tile| matches!(tile, Tile::Trace(_)))
            .count();

        let Some(start) = grid
            .indexed_iter()
            .find_map(|(point, tile)| matches!(tile, Tile::Trace(_)).then_some(point))
        else {
            return ConstraintStatus::Violated;
        };

        let mut visited = Grid::new(grid.width(), grid.height(), false);

        let mut stack = vec![start];
        let mut reached = 0;

        visited[start] = true;

        while let Some(point) = stack.pop() {
            reached += 1;

            for neighbor in Self::possible_neighbors(grid, point) {
                if !visited[neighbor] {
                    visited[neighbor] = true;
                    stack.push(neighbor);
                }
            }
        }

        if reached != total {
            return ConstraintStatus::Violated;
        }

        if grid.iter().any(|tile| tile.is_unresolved()) {
            ConstraintStatus::Undetermined
        } else {
            ConstraintStatus::Satisfied
        }
    }

    fn single_circuit(grid: &Grid<Tile>) -> ConstraintStatus {
        let total = grid
            .iter()
            .filter(|tile| matches!(tile, Tile::Trace(_)))
            .count();

        if total == 0 {
            return ConstraintStatus::Violated;
        }

        let mut visited = Grid::new(grid.width(), grid.height(), false);

        for (start, tile) in grid.indexed_iter() {
            if !matches!(tile, Tile::Trace(_)) || visited[start] {
                continue;
            }

            let mut previous = None;
            let mut current = start;
            let mut length = 0;

            loop {
                if visited[current] {
                    if current == start {
                        return if length == total {
                            ConstraintStatus::Satisfied
                        } else {
                            ConstraintStatus::Violated
                        };
                    }

                    break;
                }

                visited[current] = true;
                length += 1;

                let next = Self::forced_neighbors(grid, current)
                    .find(|&neighbor| Some(neighbor) != previous);

                let Some(next) = next else {
                    break;
                };

                previous = Some(current);
                current = next;
            }
        }

        ConstraintStatus::Undetermined
    }

    fn trace_neighbors<'a, F>(
        grid: &'a Grid<Tile>,
        point: Point,
        mask: F,
    ) -> impl Iterator<Item = Point> + 'a
    where
        F: Fn(TraceCandidates) -> u8 + 'a,
    {
        let current_mask = match grid.get(point) {
            Some(Tile::Trace(candidates)) => mask(*candidates),
            _ => 0,
        };

        Direction::all().into_iter().filter_map(move |direction| {
            if current_mask & direction.mask() == 0 {
                return None;
            }

            let neighbor = point + direction.delta();

            let Tile::Trace(other) = grid.get(neighbor)? else {
                return None;
            };

            if mask(*other) & direction.opposite().mask() == 0 {
                return None;
            }

            Some(neighbor)
        })
    }

    fn forced_neighbors(grid: &Grid<Tile>, point: Point) -> impl Iterator<Item = Point> + '_ {
        Self::trace_neighbors(grid, point, TraceCandidates::required)
    }

    fn possible_neighbors(grid: &Grid<Tile>, point: Point) -> impl Iterator<Item = Point> + '_ {
        Self::trace_neighbors(grid, point, TraceCandidates::allowed)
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
                        let (required, allowed) = candidates.connection_masks();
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

        let changed = candidates.restrict(required, forbidden);

        if candidates.is_empty() {
            return Err(Contradiction);
        }

        Ok(changed)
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
