use aoc_common::grid::Grid;
use aoc_common::point::Point;
use aoc_common::rectangle::Rectangle;
use aoc_toolkit::core::Day;
use std::str::FromStr;

enum Action {
    TurnOn,
    TurnOff,
    Toggle,
}

impl Action {
    fn apply_binary(&self, current: bool) -> bool {
        match self {
            Action::TurnOn => true,
            Action::TurnOff => false,
            Action::Toggle => !current,
        }
    }

    fn apply_brightness(&self, current: u32) -> u32 {
        match self {
            Action::TurnOn => current + 1,
            Action::TurnOff => current.saturating_sub(1),
            Action::Toggle => current + 2,
        }
    }

    pub fn parse_prefix(input: &str) -> Result<(Self, &str), ()> {
        if let Some(v) = input.strip_prefix("turn on") {
            Ok((Self::TurnOn, v))
        } else if let Some(v) = input.strip_prefix("turn off") {
            Ok((Self::TurnOff, v))
        } else if let Some(v) = input.strip_prefix("toggle") {
            Ok((Self::Toggle, v))
        } else {
            Err(())
        }
    }
}

struct Instruction {
    action: Action,
    rectangle: Rectangle,
}

impl FromStr for Instruction {
    type Err = ();

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let (action, area) = Action::parse_prefix(line)?;
        let rectangle = area
            .trim()
            .split_once(" through ")
            .map(|(from, to)| {
                (
                    from.split_once(',')
                        .map(|s| Point::try_from(s).unwrap())
                        .unwrap(),
                    to.split_once(',')
                        .map(|s| Point::try_from(s).unwrap())
                        .unwrap(),
                )
            })
            .map(Rectangle::from)
            .unwrap();

        Ok(Instruction { action, rectangle })
    }
}

#[derive(Default)]
pub struct Solver {
    instructions: Vec<Instruction>,
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        self.instructions = data.lines().map(|line| line.parse().unwrap()).collect();
    }

    fn task1(&self) -> String {
        self.solve(false, Action::apply_binary)
            .iter()
            .filter(|&&p| p)
            .count()
            .to_string()
    }

    fn task2(&self) -> String {
        self.solve(0u32, Action::apply_brightness)
            .iter()
            .sum::<u32>()
            .to_string()
    }
}

impl Solver {
    fn solve<T, F>(&self, initial: T, apply: F) -> Grid<T>
    where
        T: Clone + Copy,
        F: Fn(&Action, T) -> T,
    {
        let mut grid = Grid::new(1000, 1000, initial);

        self.instructions.iter().for_each(|instruction| {
            instruction.rectangle.positions().for_each(|point| {
                let light = grid.get_mut(point).expect("Point out of bounds");
                *light = apply(&instruction.action, *light);
            });
        });

        grid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task1_1() {
        let data = "turn on 0,0 through 999,999";
        let mut solver = Solver::default();
        solver.parse(data.to_owned());
        assert_eq!(solver.task1(), "1000000");
    }

    #[test]
    fn task1_2() {
        let data = "turn on 0,0 through 2,2";
        let mut solver = Solver::default();
        solver.parse(data.to_owned());
        assert_eq!(solver.task1(), "9");
    }

    #[test]
    fn task1_3() {
        let data = "turn on 0,0 through 0,0";
        let mut solver = Solver::default();
        solver.parse(data.to_owned());
        assert_eq!(solver.task1(), "1");
    }

    #[test]
    fn task1_4() {
        let data = "toggle 0,0 through 999,0";
        let mut solver = Solver::default();
        solver.parse(data.to_owned());
        assert_eq!(solver.task1(), "1000");
    }

    #[test]
    fn task1_5() {
        let data = "turn off 0,0 through 999,999";
        let mut solver = Solver::default();
        solver.parse(data.to_owned());
        assert_eq!(solver.task1(), "0");
    }

    #[test]
    fn task1_6() {
        let data = "turn on 0,0 through 2,2\ntoggle 0,0 through 1,1";
        let mut solver = Solver::default();
        solver.parse(data.to_owned());
        assert_eq!(solver.task1(), "5");
    }

    #[test]
    fn task2_1() {
        let data = "turn on 0,0 through 0,0";
        let mut solver = Solver::default();
        solver.parse(data.to_owned());
        assert_eq!(solver.task2(), "1");
    }

    #[test]
    fn task2_2() {
        let data = "toggle 0,0 through 999,999";
        let mut solver = Solver::default();
        solver.parse(data.to_owned());
        assert_eq!(solver.task2(), "2000000");
    }
}
