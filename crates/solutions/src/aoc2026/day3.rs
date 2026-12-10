use aoc_common::geometry::grid::Grid;
use aoc_common::geometry::point::Point;
use aoc_common::geometry::vector::Vector2;
use aoc_toolkit::core::Day;
use std::cmp::min;

#[derive(Default)]
pub struct Solver {
    forest: Grid<bool>,
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        self.forest = Grid::try_parse(&data, |c| c == '#').unwrap();
    }

    fn task1(&self) -> String {
        self.find_all_squares(|_point, _dx| 0).to_string()
    }

    fn task2(&self) -> String {
        self.find_all_squares(|point, dx| self.dy_max(point, dx))
            .to_string()
    }
}

impl Solver {
    fn dx_max(&self, point: &Point) -> usize {
        min(
            self.forest.width() - 1 - point.x as usize,
            self.forest.height() - 1 - point.y as usize,
        )
    }

    fn dy_max(&self, point: &Point, dx: usize) -> usize {
        min(
            usize::try_from(point.x).unwrap(),
            self.forest.height() - 1 - usize::try_from(point.y).unwrap() - dx,
        )
    }

    fn check_square(&self, point: &Point, d: Vector2) -> bool {
        let rotated = d.rotate_cw();

        [d, rotated, d + rotated]
            .iter()
            .all(|p| self.forest[*point + *p])
    }

    fn find_all_squares<F>(&self, get_dy: F) -> usize
    where
        F: Fn(&Point, usize) -> usize,
    {
        self.forest
            .positions()
            .filter(|p| self.forest[*p])
            .fold(0, |acc, point| {
                let dx_max = self.dx_max(&point);
                acc + (1..=dx_max)
                    .flat_map(|dx| {
                        let dy_max = get_dy(&point, dx);
                        (0..=dy_max).map(move |dy| Vector2::new(dx as i64, dy as i64))
                    })
                    .filter(|vector| self.check_square(&point, *vector))
                    .count()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_1_1() {
        let squares: Vec<&str> = vec![
            "#...#\n.....\n.....\n.....\n#...#",
            ".#..#\n.....\n.....\n.#..#\n.....",
            ".....\n.....\n.##..\n.##..\n.....",
            "#.###\n.##.#\n##.##\n.#.#.\n.##.#",
        ];
        for s in squares {
            let mut solver = Solver::default();
            solver.parse(s.to_string());
            assert_eq!(solver.task1(), "1");
        }
    }

    #[test]
    fn task_1_2() {
        let squares: Vec<&str> = vec![
            "#..#\n.##.\n.##.\n#..#",
            "#...#\n.....\n..#.#\n.....\n#.#.#",
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
            ".##..\n.##.#\n.....\n#.##.\n..##.",
        ];
        for s in squares {
            let mut solver = Solver::default();
            solver.parse(s.to_string());
            assert_eq!(solver.task1(), "2");
        }
    }

    #[test]
    fn task_1_5() {
        let square = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        let mut solver = Solver::default();
        solver.parse(square.to_string());
        assert_eq!(solver.task1(), "5");
    }

    #[test]
    fn task_1_30() {
        let square = "#####\n#####\n#####\n#####\n#####";
        let mut solver = Solver::default();
        solver.parse(square.to_string());
        assert_eq!(solver.task1(), "30");
    }

    #[test]
    fn task_2_1() {
        let squares: Vec<&str> = vec![
            "#...#\n.....\n.....\n.....\n#...#",
            ".#...\n....#\n.....\n#....\n...#.",
            "..#..\n.....\n#...#\n.....\n..#..",
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
        ];

        for s in squares {
            let mut solver = Solver::default();
            solver.parse(s.to_string());
            assert_eq!(solver.task2(), "1");
        }
    }

    #[test]
    fn task_2_6() {
        let squares: Vec<&str> = vec![
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
        ];

        for s in squares {
            let mut solver = Solver::default();
            solver.parse(s.to_string());
            assert_eq!(solver.task2(), "6");
        }
    }

    #[test]
    fn task_2_5() {
        let square = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
        let mut solver = Solver::default();
        solver.parse(square.to_string());
        assert_eq!(solver.task2(), "5");
    }

    #[test]
    fn task_2_196() {
        let square = "#######\n#######\n#######\n#######\n#######\n#######\n#######";
        let mut solver = Solver::default();
        solver.parse(square.to_string());
        assert_eq!(solver.task2(), "196");
    }
}
