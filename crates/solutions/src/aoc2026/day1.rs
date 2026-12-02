use std::collections::{HashMap};
use aoc_toolkit::core::Day;

#[derive(Default)]
pub struct Solver {
    data: Vec<(i64,i64)>,
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        let mut groups : HashMap<i64,i64> = HashMap::new();

        data.lines().map(|num| {
            num.parse::<i64>().unwrap()
        }).for_each(|num| {
            *groups.entry(num).or_insert(0) += 1;
        });

        self.data = groups.iter().map(|(k,v)|(*k,*v)).collect::<Vec<_>>();
        self.data.sort_by_key(|(_,v)|*v);
    }

    fn task1(&self) -> String {
        self.data.iter().rev().take(3).fold(1i64, |acc, (k, _)| {
            acc * k
        }).to_string()

    }

    fn task2(&self) -> String {
        self.data.iter().take(3).fold(1i64, |acc, (k, _)| {
            acc * k
        }).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn task_1() {
        let mut day = Solver::default();
        day.parse(INPUT.to_string());

        assert_eq!(day.task1(), "186276");
    }

    #[test]
    fn task_2() {
        let mut day = Solver::default();
        day.parse(INPUT.to_string());

        assert_eq!(day.task2(), "193050");
    }
}