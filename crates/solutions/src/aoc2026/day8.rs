use aoc_common::algebra::sequences::{Sequence, TriangularSequence};
use aoc_toolkit::core::Day;

#[derive(Default)]
pub struct Solver {
    seed: String,
    start: usize,
    length: usize,
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        let [seed, start, length]: [&str; 3] = data
            .lines()
            .map(|line| {
                let words: Vec<_> = line.split_whitespace().collect();
                match words.as_slice() {
                    ["Seed:", seed] => *seed,
                    ["Password", "start:", start] => *start,
                    ["Password", "length:", length] => *length,
                    _ => panic!("Invalid command"),
                }
            })
            .collect::<Vec<&str>>()
            .try_into()
            .expect("Expected exactly 3 elements");
        self.seed = seed.to_string();
        self.start = start.parse().unwrap();
        self.length = length.parse().unwrap();
    }

    fn task1(&self) -> String {
        self.solve(self.start)
    }

    fn task2(&self) -> String {
        self.solve(self.start + 100_000_000_000_000)
    }
}

impl Solver {
    fn solve(&self, start: usize) -> String {
        (start..start + self.length)
            .map(|position| self.source_position(position) - 1)
            .map(|position| self.seed.as_bytes()[position] as char)
            .collect::<String>()
    }

    fn source_position(&self, position: usize) -> usize {
        let seed_len = self.seed.len();
        if position <= seed_len {
            return position;
        }
        let step = TriangularSequence.ceil_index((position - seed_len) as u64);
        let appended = TriangularSequence.nth(step);
        let total_len = seed_len + usize::try_from(appended).unwrap();
        let offset = total_len - position;
        self.source_position(step + offset)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    // Paste the public puzzle examples here (they may differ between parts).
    const EXAMPLE: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8";

    #[test]
    fn task1() {
        let mut solver = Solver::default();
        solver.parse(EXAMPLE.to_owned());
        assert_eq!(solver.task1(), "dceacbed");
    }

    #[test]
    fn task2() {
        let mut solver = Solver::default();
        solver.parse(EXAMPLE.to_owned());
        assert_eq!(solver.task2(), "edebcaac");
    }
}
