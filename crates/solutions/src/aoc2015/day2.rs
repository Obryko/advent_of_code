use aoc_toolkit::core::Day;

#[derive(Default)]
pub struct Solver {
    boxes: Vec<[i64; 3]>,
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        self.boxes = data
            .lines()
            .map(|l| {
                l.split('x')
                    .map(|d| d.parse::<i64>().unwrap())
                    .take(3)
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap()
            })
            .collect();
    }

    fn task1(&self) -> String {
        self.solve(|package| {
            let areas = [
                package[0] * package[1],
                package[0] * package[2],
                package[1] * package[2],
            ];

            (areas.iter().sum::<i64>() * 2) + areas.iter().min().unwrap_or(&0i64)
        })
    }

    fn task2(&self) -> String {
        self.solve(|package| {
            let mut areas = *package;
            areas.sort_unstable();

            ((areas[0] + areas[1]) * 2) + areas.iter().product::<i64>()
        })
    }
}

impl Solver {
    pub fn solve<F>(&self, mapper: F) -> String
    where
        F: FnMut(&[i64; 3]) -> i64,
    {
        self.boxes.iter().map(mapper).sum::<i64>().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task1() {
        let data = "2x3x4\n1x1x10".to_string();
        let mut solver = Solver::default();
        solver.parse(data);
        assert_eq!(solver.task1(), "101");
    }

    #[test]
    fn task2() {
        let data = "2x3x4\n1x1x10".to_string();
        let mut solver = Solver::default();
        solver.parse(data);
        assert_eq!(solver.task2(), "48");
    }
}
