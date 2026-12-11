use aoc_toolkit::core::Day;
use std::collections::HashMap;

struct Routes([char; 6]);

impl Routes {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn get(&self, color: char) -> (usize, &char) {
        match self.0.iter().enumerate().find(|&(_, c)| *c == color) {
            Some(route) => route,
            None => {
                panic!("Unsupported color {color}");
            }
        }
    }

    fn index_of(&self, color: char) -> usize {
        self.get(color).0
    }

    fn distance(&self, from: char, to: char) -> i32 {
        let distance = self.index_of(to) as i32 - self.index_of(from) as i32;

        if distance <= 0 {
            return distance + i32::try_from(self.len()).unwrap();
        }
        distance
    }

    fn descending_from(&self, start: char) -> impl Iterator<Item = &char> {
        self.get(start);
        self.0
            .iter()
            .rev()
            .cycle()
            .skip_while(move |c| **c != start)
            .take(self.len())
    }
}

const ROUTES: Routes = Routes(['r', 'o', 'y', 'g', 'b', 'v']);

#[derive(Default)]
pub struct Solver {
    program: Vec<char>,
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        self.program = data.chars().filter(|c| c != &'\n').collect();
    }

    fn task1(&self) -> String {
        self.program
            .iter()
            .fold(('r', 0), |acc, &next| {
                let step = ROUTES.distance(acc.0, next);
                (next, acc.1 + step)
            })
            .1
            .to_string()
    }

    fn task2(&self) -> String {
        let frequencies: HashMap<char, usize> =
            self.program
                .iter()
                .fold(HashMap::new(), |mut acc, current| {
                    *acc.entry(*current).or_insert(0) += 1;
                    acc
                });

        let order = ROUTES.descending_from('r');

        order
            .filter_map(|o| match frequencies.get(o) {
                Some(&count) if count > 0 => Some((o, count)),
                _ => None,
            })
            .fold(('r', 0_i32), |(current, total), (&next, count)| {
                let step = ROUTES.distance(current, next);
                let counted: i32 = (ROUTES.len() * (count - 1)).try_into().unwrap();
                (next, total + step + counted)
            })
            .1
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_1_1() {
        const INPUT: &str = "roygbv";

        let mut day = Solver::default();
        day.parse(INPUT.to_string());

        assert_eq!(day.task1(), "11");
    }

    #[test]
    fn task_1_2() {
        const INPUT: &str = "vbgyor";

        let mut day = Solver::default();
        day.parse(INPUT.to_string());

        assert_eq!(day.task1(), "30");
    }

    #[test]
    fn task_1_3() {
        const INPUT: &str = "vvvvvv";

        let mut day = Solver::default();
        day.parse(INPUT.to_string());

        assert_eq!(day.task1(), "35");
    }
    #[test]
    fn task_2_1() {
        const INPUT: &str = "vrvbvg";

        let mut day = Solver::default();
        day.parse(INPUT.to_string());

        assert_eq!(day.task2(), "33");
    }

    #[test]
    fn task_2_2() {
        const INPUT: &str = "groovyyoyo";

        let mut day = Solver::default();
        day.parse(INPUT.to_string());

        assert_eq!(day.task2(), "55");
    }

    #[test]
    fn task_2_3() {
        const INPUT: &str = "roygbvroygbvroygbv";

        let mut day = Solver::default();
        day.parse(INPUT.to_string());

        assert_eq!(day.task2(), "103");
    }
}
