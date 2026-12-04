use std::ops::Add;
use aoc_toolkit::core::Day;

#[derive(Default)]
pub struct Solver {
    parentheses: Vec<i64>,
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        self.parentheses = data.chars().map(|c| {
            match c {
                '(' => 1,
                ')' => -1,
                _ => panic!("Invalid char: {}", c),
            }
        }).collect();
    }

    fn task1(&self) -> String {
        self.parentheses.iter().sum::<i64>().to_string()
    }

    fn task2(&self) -> String {
        self.parentheses.iter()
            .scan(0, |acc, &value| {
                *acc += value;
                Some(*acc)
            })
            .position(|value| value == -1).unwrap().add(1).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task1_0() {
        let floors = vec!["(())", "()()"];
        for floor in floors {
            let mut solver = Solver::default();
            solver.parse(floor.to_string());
            assert_eq!(solver.task1(), "0");
        }
    }

    #[test]
    fn task1_3() {
        let floors = vec!["(((", "(()(()(", "))((((("];
        for floor in floors {
            let mut solver = Solver::default();
            solver.parse(floor.to_string());
            assert_eq!(solver.task1(), "3");
        }
    }

    #[test]
    fn task1_minus1() {
        let floors = vec!["())", "))("];
        for floor in floors {
            let mut solver = Solver::default();
            solver.parse(floor.to_string());
            assert_eq!(solver.task1(), "-1");
        }
    }

    #[test]
    fn task1_minus3() {
        let floors = vec![")))", ")())())"];
        for floor in floors {
            let mut solver = Solver::default();
            solver.parse(floor.to_string());
            assert_eq!(solver.task1(), "-3");
        }
    }

    #[test]
    fn task2_1() {
        let mut solver = Solver::default();
        solver.parse(")".to_owned());
        assert_eq!(solver.task2(), "1");
    }

    #[test]
    fn task2_5() {
        let mut solver = Solver::default();
        solver.parse("()())".to_owned());
        assert_eq!(solver.task2(), "5");
    }
}
