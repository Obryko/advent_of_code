use aoc_toolkit::core::Day;
use std::collections::HashMap;

#[derive(Default)]
pub struct Solver {
    behaviors: Vec<Behavior>,
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        self.behaviors = data.lines().map(|s| Behavior(s.to_string())).collect();
    }

    fn task1(&self) -> String {
        self.solve(Behavior::is_nice_1)
    }

    fn task2(&self) -> String {
        self.solve(Behavior::is_nice_2)
    }
}

impl Solver {
    fn solve<F>(&self, mut pattern: F) -> String
    where
        F: FnMut(&Behavior) -> bool,
    {
        self.behaviors
            .iter()
            .filter(|behavior| pattern(behavior))
            .count()
            .to_string()
    }
}

struct Behavior(String);

impl Behavior {
    const VOWELS: &str = "aeiou";
    const FORBIDDEN: [&str; 4] = ["ab", "cd", "pq", "xy"];

    fn is_nice_1(&self) -> bool {
        self.has_at_least_three_vowels()
            && self.has_adjacent_repeat()
            && !self.has_forbidden_substring()
    }
    fn has_at_least_three_vowels(&self) -> bool {
        self.0
            .chars()
            .filter(|c| Self::VOWELS.contains(*c))
            .take(3)
            .count()
            == 3
    }
    fn has_adjacent_repeat(&self) -> bool {
        self.0.as_bytes().windows(2).any(|w| w[0] == w[1])
    }
    fn has_forbidden_substring(&self) -> bool {
        Self::FORBIDDEN.iter().any(|c| self.0.contains(c))
    }

    fn is_nice_2(&self) -> bool {
        self.has_repeated_non_overlapping_pair() && self.has_repeat_with_gap()
    }

    fn has_repeated_non_overlapping_pair(&self) -> bool {
        let mut pairs = HashMap::<[u8; 2], usize>::new();

        self.0.as_bytes().windows(2).enumerate().any(|(i, window)| {
            let first = *pairs.entry([window[0], window[1]]).or_insert(i);

            i - first >= 2
        })
    }

    fn has_repeat_with_gap(&self) -> bool {
        self.0.as_bytes().windows(3).any(|w| w[0] == w[2])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the public puzzle examples here (they may differ between parts).
    const NICE_1_1: &str = "ugknbfddgicrmopn";
    const NICE_2_1: &str = "aaa";
    const NAUGHTY_1_1: &str = "jchzalrnumimnmhp";
    const NAUGHTY_2_1: &str = "haegwjzuvuyypxyu";
    const NAUGHTY_3_1: &str = "dvszwmarrgswjxmb";

    #[test]
    fn behavior_is_nice_1() {
        let behaviors = [NICE_1_1, NICE_2_1];

        for behavior in behaviors.iter() {
            assert!(Behavior(behavior.to_string()).is_nice_1());
        }
    }

    #[test]
    fn behavior_is_naughty_1() {
        let behaviors = [NAUGHTY_1_1, NAUGHTY_2_1, NAUGHTY_3_1];

        for behavior in behaviors.iter() {
            assert!(!Behavior(behavior.to_string()).is_nice_1());
        }
    }

    #[test]
    fn task1() {
        let data = [NICE_1_1, NICE_2_1, NAUGHTY_1_1, NAUGHTY_2_1, NAUGHTY_3_1].join("\n");
        let mut solver = Solver::default();
        solver.parse(data);
        assert_eq!(solver.task1(), "2");
    }

    const NICE_1_2: &str = "qjhvhtzxzqqjkmpb";
    const NICE_2_2: &str = "xxyxx";
    const NAUGHTY_1_2: &str = "uurcxstgmygtbstg";
    const NAUGHTY_2_2: &str = "ieodomkazucvgmuy";

    #[test]
    fn behavior_is_nice_2() {
        let behaviors = [NICE_1_2, NICE_2_2];

        for behavior in behaviors.iter() {
            assert!(Behavior(behavior.to_string()).is_nice_2());
        }
    }

    #[test]
    fn behavior_is_naughty_2() {
        let behaviors = [NAUGHTY_1_2, NAUGHTY_2_2];

        for behavior in behaviors.iter() {
            assert!(!Behavior(behavior.to_string()).is_nice_2());
        }
    }

    #[test]
    fn task2() {
        let data = [NICE_1_2, NICE_2_2, NAUGHTY_1_2, NAUGHTY_2_2].join("\n");
        let mut solver = Solver::default();
        solver.parse(data);
        assert_eq!(solver.task2(), "2");
    }
}
