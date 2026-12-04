use aoc_toolkit::core::Day;
use std::ops::Add;

#[derive(Default)]
pub struct Solver {
    input: String,
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        self.input = data.replace('\n', "");
    }

    fn task1(&self) -> String {
        (1..=u64::MAX)
            .find(|n| {
                let result = md5::compute(self.input.clone().add(n.to_string().as_str()));
                result[0] == 0 && result[1] == 0 && result[2] >> 4 == 0
            })
            .unwrap()
            .to_string()
    }

    fn task2(&self) -> String {
        (1..=u64::MAX)
            .find(|n| {
                let result = md5::compute(self.input.clone().add(n.to_string().as_str()));
                result.iter().take(3).all(|&x| x == 0)
            })
            .unwrap()
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task1_1() {
        let data = "abcdef".to_string();
        let mut solver = Solver::default();
        solver.parse(data);
        assert_eq!(solver.task1(), "609043");
    }

    #[test]
    fn task1_2() {
        let data = "pqrstuv".to_string();
        let mut solver = Solver::default();
        solver.parse(data);
        assert_eq!(solver.task1(), "1048970");
    }
}
